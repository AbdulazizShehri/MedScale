#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Zero-dependency MedScale v0.1.0 synthetic FHIR, redaction, and catalog example."""
from __future__ import annotations

from collections import Counter
import json
from pathlib import Path
import sys


def main() -> int:
    here = Path(__file__).resolve()
    repo_root = here.parents[2]
    python_src = repo_root / "integrations" / "clinical-evidence-python" / "src"
    if not python_src.is_dir():
        raise FileNotFoundError(f"Expected Python package source at {python_src}")
    sys.path.insert(0, str(python_src))

    import medscale_clinical as mc  # noqa: E402

    bundle_path = here.with_name("synthetic-research-bundle.json")
    bundle = json.loads(bundle_path.read_text(encoding="utf-8"))
    resource_counts = Counter(
        entry.get("resource", {}).get("resourceType", "Unknown")
        for entry in bundle.get("entry", [])
    )

    synthetic_note = (
        "Synthetic note: Alex Example (DOB 1986-04-12, SYN-MRN-0001) "
        "recorded heart rate 72 /min and body temperature 36.8 Cel."
    )
    recognizer = mc.CustomRecognizer(
        deny_patterns={
            "NAME": [r"\bAlex Example\b"],
            "DATE": [r"\b\d{4}-\d{2}-\d{2}\b"],
            "MEDICAL_RECORD_NUMBER": [r"\bSYN-MRN-\d{4}\b"],
        }
    )
    detected = sorted(recognizer.detect_entities(synthetic_note), key=lambda e: e.start)

    chunks: list[str] = []
    cursor = 0
    for entity in detected:
        chunks.append(synthetic_note[cursor:entity.start])
        canonical = mc.normalize_label(entity.label, "en")
        chunks.append(f"[{canonical}]")
        cursor = entity.end
    chunks.append(synthetic_note[cursor:])
    masked_note = "".join(chunks)

    en_pattern_count = len(mc.get_patterns_for_language("en"))
    manifest_path = repo_root / "third_party" / "medscale-model-catalog-v3" / "models.jsonl"
    catalog_matches = mc.search_models(
        query="anatomy",
        manifest_path=manifest_path,
    )[:3]

    summary = {
        "medscale_clinical_version": mc.__version__,
        "bundle_id": bundle.get("id"),
        "bundle_resource_counts": dict(sorted(resource_counts.items())),
        "en_builtin_pattern_rules": en_pattern_count,
        "synthetic_note_original": synthetic_note,
        "synthetic_note_redacted": masked_note,
        "detected_entities": [
            {
                "label": entity.label,
                "canonical_label": mc.normalize_label(entity.label, "en"),
                "start": entity.start,
                "end": entity.end,
            }
            for entity in detected
        ],
        "sample_catalog_matches": [
            {
                "medscale_catalog_id": item.medscale_catalog_id,
                "display_name": item.display_name,
                "license": item.license,
                "qualification_tier": item.qualification.highest_tier,
                "execution_status": item.execution_status,
            }
            for item in catalog_matches
        ],
    }
    print(json.dumps(summary, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
