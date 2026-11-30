"""Tests for offline verification and deduplication of model execution receipts."""
from __future__ import annotations

import copy
import json
from pathlib import Path
import shutil
import tempfile
import unittest

from scripts.verify_execution_receipts import verify_receipts

REPO_ROOT = Path(__file__).resolve().parents[2]


class ExecutionReceiptVerificationTests(unittest.TestCase):
    def test_repository_receipts_verify_cleanly(self):
        counts = verify_receipts(REPO_ROOT)
        self.assertEqual(
            counts,
            {
                "catalog_models": 2266,
                "unique_catalog_executed_models": 1473,
                "unique_external_multifamily_models": 4,
                "total_unique_executed_models": 1477,
                "supplemental_deep_telemetry_reruns": 5,
                "total_execution_receipts": 1482,
                "measured_over_bound": 262,
                "clinically_validated_models": 0,
            },
        )

    def test_missing_rerun_flag_or_non_zero_clinical_claim_fails(self):
        with tempfile.TemporaryDirectory(prefix="medscale-receipt-test-") as tmp:
            root = Path(tmp)
            for rel in (
                "third_party/medscale-model-catalog-v3",
                "crates/medscale-pack/src",
                "evidence/103-local-model-catalog",
            ):
                (root / rel).mkdir(parents=True, exist_ok=True)
            for rel in (
                "third_party/medscale-model-catalog-v3/source.json",
                "third_party/medscale-model-catalog-v3/models.jsonl",
                "crates/medscale-pack/src/compatibility.rs",
            ):
                shutil.copy2(REPO_ROOT / rel, root / rel)

            receipts_rel = "evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json"
            original = json.loads((REPO_ROOT / receipts_rel).read_text(encoding="utf-8"))

            tampered = copy.deepcopy(original)
            tampered["summary"]["clinically_validated_models"] = 1
            (root / receipts_rel).write_text(json.dumps(tampered), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "clinically_validated_models"):
                verify_receipts(root)

            tampered = copy.deepcopy(original)
            tampered["wave_g_catalog_qualification"]["results"][0]["in_compatibility_registry"] = False
            (root / receipts_rel).write_text(json.dumps(tampered), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "in_compatibility_registry"):
                verify_receipts(root)

            tampered = copy.deepcopy(original)
            tampered["wave_g_catalog_qualification"]["results"][1]["repo_id"] = (
                tampered["wave_g_catalog_qualification"]["results"][0]["repo_id"]
            )
            (root / receipts_rel).write_text(json.dumps(tampered), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "duplicate supplemental rerun"):
                verify_receipts(root)

            tampered = copy.deepcopy(original)
            tampered["wave_g_catalog_qualification"]["results"][0]["revision"] = "0" * 40
            (root / receipts_rel).write_text(json.dumps(tampered), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "revision mismatch"):
                verify_receipts(root)

            tampered = copy.deepcopy(original)
            tampered["summary"]["asr_executed"] = 99
            (root / receipts_rel).write_text(json.dumps(tampered), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "summary.asr_executed"):
                verify_receipts(root)


if __name__ == "__main__":
    unittest.main()
