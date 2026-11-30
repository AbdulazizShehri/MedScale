from __future__ import annotations

import os
from pathlib import Path
import sys
import tempfile
import unittest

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


if __name__ == "__main__":
    unittest.main()
