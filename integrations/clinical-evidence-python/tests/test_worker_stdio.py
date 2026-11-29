# SPDX-License-Identifier: Apache-2.0
"""Tests for bounded offline JSON-over-stdio Python clinical worker."""

from __future__ import annotations

from medscale_clinical.worker_stdio import dispatch_request


def test_worker_stdio_ping_capabilities_and_deidentify() -> None:
    assert dispatch_request({"op": "ping"})["offline"] is True
    caps = dispatch_request({"op": "capabilities"})
    assert caps["ok"] is True
    assert "ucum_normalize" in caps["supported_ops"]
    assert caps["inventory"]["python_modules"] >= 1500

    deid = dispatch_request({"op": "deidentify", "text": "Synthetic MRN: 123456"})
    assert deid["ok"] is True
    assert deid["span_count"] >= 1


def test_worker_stdio_ucum_reconcile_and_specialty_extract() -> None:
    ucum = dispatch_request(
        {"op": "ucum_normalize", "value": 120, "from_unit": "mg/dL", "to_unit": "g/L"}
    )
    assert ucum["ok"] is True
    assert ucum["proposal_only"] is True
    assert ucum["result"]["status"] == "ok"

    rec = dispatch_request(
        {
            "op": "med_reconcile",
            "mentions": [
                {
                    "text": "metformin 500 mg oral",
                    "ingredient": "metformin",
                    "status": "continued",
                    "offset": [0, 21],
                },
                {
                    "text": "metformin 1000 mg oral",
                    "ingredient": "metformin",
                    "status": "changed",
                    "offset": [25, 47],
                    "effective_time": "2026-01-02T00:00:00Z",
                },
            ],
        }
    )
    assert rec["ok"] is True
    assert rec["reconciled_count"] == 1

    path = dispatch_request(
        {
            "op": "specialty_extract",
            "specialty": "pathology",
            "text": "SPECIMEN: Right lung biopsy\nDIAGNOSIS: Adenocarcinoma\nGRADE: Moderately differentiated",
        }
    )
    assert path["ok"] is True
    assert len(path["profile"]["specimen"]) == 1
    assert len(path["profile"]["diagnosis"]) == 1

    rad = dispatch_request(
        {
            "op": "specialty_extract",
            "specialty": "radiology",
            "text": "FINDINGS:\nNo pleural effusion.\nIMPRESSION:\nClear lungs.",
        }
    )
    assert rad["ok"] is True
    assert rad["specialty"] == "radiology"

    dis = dispatch_request(
        {
            "op": "specialty_extract",
            "specialty": "discharge",
            "text": "DISCHARGE DIAGNOSES:\nHypertension.\nDISCHARGE MEDICATIONS:\nLisinopril 10 mg oral daily.",
        }
    )
    assert dis["ok"] is True
    assert dis["specialty"] == "discharge"


def test_worker_stdio_validation_and_subprocess_entry() -> None:
    import json
    import os
    import pathlib
    import subprocess
    import sys

    src_root = pathlib.Path(__file__).resolve().parents[1] / "src"
    env = dict(os.environ, PYTHONPATH=str(src_root))

    bad_op = subprocess.run(
        [sys.executable, "-m", "medscale_clinical.worker_stdio"],
        input=json.dumps({"op": "unknown_op"}).encode("utf-8"),
        capture_output=True,
        env=env,
        check=True,
    )
    parsed = json.loads(bad_op.stdout.decode("utf-8"))
    assert parsed["ok"] is False

    bad_type = subprocess.run(
        [sys.executable, "-m", "medscale_clinical.worker_stdio"],
        input=json.dumps({"op": "deidentify", "text": 123}).encode("utf-8"),
        capture_output=True,
        env=env,
    )
    assert bad_type.returncode == 1
    assert json.loads(bad_type.stdout.decode("utf-8"))["ok"] is False
