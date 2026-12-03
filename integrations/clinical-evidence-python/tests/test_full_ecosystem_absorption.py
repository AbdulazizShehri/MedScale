# SPDX-License-Identifier: Apache-2.0
"""Verification tests for Wave B full OpenMed ecosystem absorption."""

from __future__ import annotations

import ast
import importlib
import json
import pathlib
import subprocess
import sys

import pytest

INTEGRATIONS_DIR = pathlib.Path(__file__).resolve().parents[2]
PKG_ROOT = INTEGRATIONS_DIR / "clinical-evidence-python" / "src" / "medscale_clinical"


def test_medscale_alias_and_version() -> None:
    import medscale
    import medscale_clinical
    from medscale_clinical.core.catalog_identity import qualify_catalog_entry
    from medscale_clinical.core.model_search import search_models

    assert medscale.__version__ == "0.1.0"
    assert medscale_clinical.__version__ == "0.1.0"
    assert medscale_clinical.CLINICAL_SAFETY_DISCLAIMER
    assert "not a diagnosis" in medscale_clinical.CLINICAL_SAFETY_DISCLAIMER.lower()
    qual = qualify_catalog_entry(
        "OpenMed/OpenMed-NER-AnatomyDetect-BioClinical-108M",
        formats=["onnx"],
        license_name="apache-2.0",
        task="token-classification",
    )
    assert qual.highest_tier == "entity_f1_benchmarked"
    assert qual.execution_status == "DISCOVERABLE"

    summary = medscale_clinical.describe_catalog_model(
        "OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M",
        formats=["onnx"],
        license_name="apache-2.0",
        task="zero-shot-ner",
    )
    assert summary.identity.medscale_catalog_id == "medscale/anatomy-medium-209m"
    assert "does not claim original authorship" in summary.provenance

    import importlib.util
    spec = importlib.util.find_spec("medscale.deploy.journey")
    assert spec is not None and spec.loader is not None
    assert spec.loader.get_code("medscale.deploy.journey") is not None
    hits = search_models(query="AnatomyDetect", limit=3) if False else search_models(query="AnatomyDetect")
    assert hits and hits[0].source_repo_id == hits[0].repo_id
    assert hasattr(hits[0], "qualification_tier") and hits[0].qualification_tier
    assert medscale.core.policy.list_policies() == medscale_clinical.core.policy.list_policies()
    assert medscale.clinical.sig_parser.parse_sig("Take 1 tablet by mouth daily") == medscale_clinical.clinical.sig_parser.parse_sig("Take 1 tablet by mouth daily")


def test_full_module_absorption_count_and_python311_syntax() -> None:
    py_files = [p for p in PKG_ROOT.rglob("*.py") if "__pycache__" not in p.parts]
    assert len(py_files) >= 1500
    for p in py_files:
        ast.parse(p.read_text(encoding="utf-8"), filename=str(p), feature_version=(3, 11))


def test_quarantined_bridges_fail_closed() -> None:
    from medscale_clinical._quarantine import QUARANTINE_CODE, QuarantinedBridgeError
    from medscale_clinical.interop.bridges import medcat, sdcmicro
    from medscale_clinical.multimodal.email import _convert_msg_to_eml_bytes, extract_email

    with pytest.raises(QuarantinedBridgeError, match=QUARANTINE_CODE):
        medcat.extract_medcat_concepts("text")
    with pytest.raises(QuarantinedBridgeError, match=QUARANTINE_CODE):
        sdcmicro.run_sdcmicro([])
    with pytest.raises(QuarantinedBridgeError, match=QUARANTINE_CODE):
        _convert_msg_to_eml_bytes(b"synthetic-msg")

    eml = b"From: a@example.org\r\nTo: b@example.org\r\nSubject: Note\r\n\r\nPatient stable.\r\n"
    doc = extract_email(eml)
    assert "Patient stable" in doc.text


def test_optional_dependencies_guard_cleanly_at_import_and_fail_when_instantiated() -> None:
    from medscale_clinical._optional_deps import OptionalDependencyError

    mod = importlib.import_module("medscale_clinical.coreml.ane_bert")
    if importlib.util.find_spec("torch") is None:
        with pytest.raises(OptionalDependencyError):
            mod.LayerNormANE(8)


def test_worker_stdio_dispatch_and_subprocess_roundtrip() -> None:
    from medscale_clinical.worker_stdio import dispatch_request

    caps = dispatch_request({"op": "capabilities"})
    assert caps["ok"] is True
    assert caps["inventory"]["python_modules"] >= 1500
    assert "medcat" in caps["quarantined_bridges"]

    deid = dispatch_request({"op": "deidentify", "text": "MRN: 987654"})
    assert deid["ok"] is True
    assert deid["span_count"] >= 1

    src_root = pathlib.Path(__file__).resolve().parents[1] / "src"
    proc = subprocess.run(
        [
            sys.executable,
            "-I",
            "-B",
            "-c",
            "import sys; sys.path.insert(0, sys.argv[1]); from medscale_clinical.worker_stdio import main; raise SystemExit(main())",
            str(src_root),
        ],
        input=json.dumps({"op": "clinical_analyze", "text": "No chest pain.", "sig": "Take 1 tab daily"}).encode("utf-8"),
        capture_output=True,
        check=True,
    )
    out = json.loads(proc.stdout.decode("utf-8"))
    assert out["ok"] is True
    assert out["negation_scope_count"] >= 1
    assert out["sig"] is not None


def test_ecosystem_directories_exist_and_have_no_binaries_or_mlkit() -> None:
    forbidden_exts = {".jar", ".onnx", ".safetensors", ".bin", ".png", ".pdf", ".apk", ".aar", ".dll", ".so", ".dylib", ".ttf", ".b64"}
    forbidden_pkg = "com.google." + "mlkit"
    for sub in (
        "clinical-evidence-python",
        "medscale-sdk-ts",
        "medscale-kit-web",
        "medscale-sdk-go",
        "medscale-cross-platform",
        "medscale-skills",
        "medscale-enterprise",
    ):
        root = INTEGRATIONS_DIR / sub
        assert root.is_dir(), f"missing integration dir {root}"
        assert (root / "LICENSE").is_file() or (root / "third_party" / "openmed" / "LICENSE").is_file()
        assert (root / "NOTICE").is_file() or (root / "third_party" / "openmed" / "NOTICE").is_file()
        for f in root.rglob("*"):
            if f.is_file() and "__pycache__" not in f.parts and ".pytest_cache" not in f.parts:
                assert f.suffix.lower() not in forbidden_exts, f"forbidden asset: {f}"
                if f.suffix.lower() in {".py", ".kt", ".swift", ".ts", ".tsx", ".js", ".gradle", ".kts", ".toml", ".md"} and "third_party" not in f.parts:
                    txt = f.read_text(encoding="utf-8", errors="ignore")
                    assert forbidden_pkg not in txt, f"forbidden mlkit ref in {f}"
