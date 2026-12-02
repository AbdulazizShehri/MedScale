from __future__ import annotations

import io
import os
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
import zipfile

SCRIPT = Path(__file__).resolve().parents[1] / "audit_medscale_identity.py"
sys.path.insert(0, str(SCRIPT.parent))
import audit_medscale_identity  # noqa: E402


class AuditMedScaleIdentityTests(unittest.TestCase):
    def test_strict_passes_on_repository_head(self) -> None:
        repo_root = Path(__file__).resolve().parents[2]
        grouped = audit_medscale_identity.scan_repository(repo_root)
        self.assertEqual(
            grouped["unnecessary_inherited_branding"],
            [],
            f"Unexpected inherited branding: {grouped['unnecessary_inherited_branding'][:10]}",
        )

    def test_flags_product_ui_and_bypass_attempts(self) -> None:
        for rel_path, snippet in [
            ("apps/desktop-tauri/src/pages/Home.tsx", "<h1>Welcome to OpenMed Clinical Studio</h1>"),
            ("apps/desktop-tauri/src/pages/Home.tsx", "<p>Powered by OpenMed (legacy studio)</p>"),
            ("apps/desktop-tauri/src/pages/Home.tsx", '<span data-id="OpenMed-Clinical-Studio">'),
            ("web/src/app/page.tsx", "<p>MedOrigin models.jsonl viewer</p>"),
            ("web/src/app/page.tsx", "<p>EverHealth / ScaleFold runtime</p>"),
            ("integrations/medscale-sdk-ts/src/index.ts", 'export const PRODUCT_NAME = "OpenMed SDK";'),
            (
                "integrations/clinical-evidence-python/src/medscale_clinical/service/redaction_app.py",
                "    <h1>OpenMed redaction review</h1>",
            ),
            (
                "integrations/clinical-evidence-python/src/medscale_clinical/cli/airgap.py",
                "  export OPENMED_OFFLINE=1",
            ),
            ("crates/medscale-cli/src/main.rs", 'println!("Powered by Open_Med open-med open_med_onnx_extra");'),
        ]:
            finding = audit_medscale_identity.classify_line(rel_path, 12, snippet)
            self.assertIsNotNone(finding, f"Expected match for {rel_path}: {snippet}")
            assert finding is not None
            self.assertEqual(
                finding.category,
                "unnecessary_inherited_branding",
                f"Expected unnecessary_inherited_branding for {rel_path}: {snippet}, got {finding}",
            )

    def test_does_not_misclassify_open_medagent_verb_as_openmed(self) -> None:
        self.assertIsNone(
            audit_medscale_identity.classify_line(
                "crates/medscale-cli/src/medagent.rs",
                51,
                "fn open_medagent_session(&self) -> Result<()>",
            )
        )

    def test_preserves_provenance_and_external_hf_identifiers(self) -> None:
        hf = audit_medscale_identity.classify_line(
            "crates/medscale-pack/src/catalog.rs",
            44,
            'let repo = "OpenMed/OpenMed-PII-SuperClinical-Small-44M-v1";',
        )
        assert hf is not None
        self.assertEqual(hf.category, "allowed_external_identifiers")

        prov = audit_medscale_identity.classify_line(
            "crates/medscale-clinical/src/privacy_v4.rs",
            2,
            "// Adapted from maziyarpanahi/openmed@5b79cae5 (openmed/core/policy.py)",
        )
        assert prov is not None
        self.assertEqual(prov.category, "allowed_provenance_and_legal")

    def test_rc_directory_audit_flags_bad_manifest_and_notices(self) -> None:
        with tempfile.TemporaryDirectory(dir=os.environ.get("TEMP")) as tmp:
            rc = Path(tmp)
            notes = rc / "RELEASE_NOTES.md"
            notes.write_text("# MedScale 0.1.0-beta.1\nZero remote calls.\n", encoding="utf-8")
            self.assertEqual(audit_medscale_identity.audit_rc_directory(rc), [])

            notice = rc / "SBOM.cdx.json"
            notice.write_text('{"name": "OpenMed-Desktop"}', encoding="utf-8")
            hits = audit_medscale_identity.audit_rc_directory(rc)
            self.assertEqual(len(hits), 1)
            self.assertEqual(hits[0].category, "unnecessary_inherited_branding")

    def test_cli_binary_audit_rejects_unnecessary_branding(self) -> None:
        with tempfile.TemporaryDirectory(dir=os.environ.get("TEMP")) as tmp:
            fake_cli = Path(tmp) / ("fake_cli.bat" if os.name == "nt" else "fake_cli.sh")
            if os.name == "nt":
                fake_cli.write_text("@echo off\r\necho Welcome to OpenMed CLI\r\n", encoding="utf-8")
            else:
                fake_cli.write_text("#!/bin/sh\necho 'Welcome to OpenMed CLI'\n", encoding="utf-8")
                fake_cli.chmod(0o755)
            hits = audit_medscale_identity.audit_cli_binary(fake_cli)
            self.assertTrue(any(h.category == "unnecessary_inherited_branding" for h in hits))

    def test_rc_archive_and_web_export_audits_flag_planted_branding(self) -> None:
        with tempfile.TemporaryDirectory(dir=os.environ.get("TEMP")) as tmp:
            rc = Path(tmp) / "rc"
            files_dir = rc / "files"
            files_dir.mkdir(parents=True)
            with zipfile.ZipFile(files_dir / "MedScale_0.1.0-beta.1_windows-x64-notices.zip", "w") as zf:
                zf.writestr(
                    "licenses/medscale-model-catalog-v3/NOTICE",
                    "Ported into OpenMed clinical-context modules under Apache-2.0.\n",
                )
            with zipfile.ZipFile(files_dir / "MedScale_0.1.0_x64-portable.zip", "w") as zf:
                zf.writestr("README.md", "# MedScale Portable\n")
            self.assertEqual(audit_medscale_identity.audit_rc_directory(rc), [])

            # Planted product branding inside an archive README.md must be flagged.
            with zipfile.ZipFile(files_dir / "MedScale_0.1.0_x64-portable.zip", "w") as zf:
                zf.writestr("README.md", "Welcome to OpenMed Clinical Studio\n")
            hits_zip = audit_medscale_identity.audit_rc_directory(rc)
            self.assertEqual(len(hits_zip), 1)
            self.assertIn("MedScale_0.1.0_x64-portable.zip!README.md", hits_zip[0].path)

            # Reset zip and verify .tar.gz member scanning too.
            with zipfile.ZipFile(files_dir / "MedScale_0.1.0_x64-portable.zip", "w") as zf:
                zf.writestr("README.md", "# MedScale Portable\n")
            tgz_path = files_dir / "medscale-0.1.0-x86_64-unknown-linux-gnu.tar.gz"
            with tarfile.open(tgz_path, "w:gz") as tf:
                payload = b"Run EverHealth CLI now\n"
                info = tarfile.TarInfo("medscale-0.1.0/README.md")
                info.size = len(payload)
                tf.addfile(info, io.BytesIO(payload))
            hits_tgz = audit_medscale_identity.audit_rc_directory(rc)
            self.assertEqual(len(hits_tgz), 1)
            self.assertIn("README.md", hits_tgz[0].path)

            web_out = Path(tmp) / "web-out"
            web_out.mkdir()
            (web_out / "index.html").write_text(
                '<html><body><p>Catalog OpenMed/OpenMed-PII-Tiny and Apache-2.0 bundles the OpenMed v3.0.0 model catalog.</p></body></html>',
                encoding="utf-8",
            )
            self.assertEqual(audit_medscale_identity.audit_web_export_directory(web_out), [])

            (web_out / "download.html").write_text(
                "<html><body><h1>Download OpenMed Desktop</h1></body></html>",
                encoding="utf-8",
            )
            web_hits = audit_medscale_identity.audit_web_export_directory(web_out)
            self.assertEqual(len(web_hits), 1)
            self.assertIn("web_out:download.html", web_hits[0].path)

    def test_web_semantic_catalog_audit_flags_source_repo_headers_and_donor_titles(self) -> None:
        with tempfile.TemporaryDirectory(dir=os.environ.get("TEMP")) as tmp:
            web_out = Path(tmp) / "web-out"
            models_dir = web_out / "models"
            models_dir.mkdir(parents=True)
            (models_dir / "index.html").write_text(
                '<table><thead><tr><th>Model</th></tr></thead><tbody><tr><td><button data-model-title="true"><span>MedScale Anatomy Medium — 209M</span></button></td></tr></tbody></table>',
                encoding="utf-8",
            )
            self.assertEqual(audit_medscale_identity.audit_web_export_directory(web_out), [])

            (models_dir / "index.html").write_text(
                '<table><thead><tr><th>Source Repository</th></tr></thead><tbody><tr><td><button data-model-title="true"><span>OpenMed/OpenMed-NER-Tiny</span></button></td></tr></tbody></table>',
                encoding="utf-8",
            )
            bad_hits = audit_medscale_identity.audit_web_export_directory(web_out)
            codes = {h.match for h in bad_hits}
            self.assertIn("STALE_COLUMN_HEADER", codes)
            self.assertIn("MODEL_TITLE_BRAND", codes)

            # Verify models-index.json tuple count & donor-leak checks too.
            data_dir = web_out / "data"
            data_dir.mkdir(parents=True)
            (data_dir / "models-index.json").write_text('{"rows": []}', encoding="utf-8")
            idx_hits = audit_medscale_identity.audit_web_export_directory(web_out)
            self.assertIn("ROW_COUNT", {h.match for h in idx_hits})


if __name__ == "__main__":
    unittest.main()
