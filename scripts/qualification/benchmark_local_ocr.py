#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Execute and record MedScale's real local OCR optical benchmark qualification report."""

from __future__ import annotations

import argparse
import json
import platform
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "integrations" / "clinical-evidence-python" / "src"))
sys.path.insert(0, str(ROOT / "integrations" / "clinical-evidence-python" / "tests"))

from medscale_clinical.multimodal.ocr_tesseract_stream import StreamingTesseractEngine
from ocr_eval_lib import has_tesseract_languages, run_optical_benchmark_suite


def main() -> int:
    parser = argparse.ArgumentParser(description="Run MedScale Local OCR optical benchmark.")
    parser.add_argument(
        "--output",
        default=str(ROOT / "target" / "ocr-qualification" / "ocr-benchmark-report.json"),
        help="Path to write the JSON benchmark report.",
    )
    args = parser.parse_args()

    exe = shutil.which("tesseract")
    if not exe:
        print("ERROR: tesseract binary not found on PATH", file=sys.stderr)
        return 2
    if not has_tesseract_languages("eng", "ara"):
        print("ERROR: tesseract traineddata missing required 'eng' and 'ara' languages", file=sys.stderr)
        return 2

    ver_proc = subprocess.run([exe, "--version"], capture_output=True, text=True, timeout=10)
    version_line = (ver_proc.stdout or ver_proc.stderr).splitlines()[0].strip()

    report = run_optical_benchmark_suite(StreamingTesseractEngine(timeout_seconds=30))
    report["environment"] = {
        "os": platform.platform(),
        "python": platform.python_version(),
        "tesseract_version": version_line,
        "pango_view_available": bool(shutil.which("pango-view")),
    }

    out_path = Path(args.output)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")

    print(f"Tesseract: {version_line}")
    print(f"Wrote OCR qualification report to {out_path}")
    for case in report["cases"]:
        cer = case.get("cer", case.get("layout_cer", "n/a"))
        wer = case.get("wer", case.get("layout_wer", "n/a"))
        print(
            f"  - {case['case']}: passed={case['passed']} words={case['word_count']} "
            f"cer={cer} wer={wer} latency_ms={case['latency_ms']} "
            f"peak_py_mb={case['peak_python_mb']} temps={case['temp_files_created']}"
        )
    print(f"Resilience: {report['resilience']}")
    print(f"Overall passed: {report['overall_passed']}")
    return 0 if report["overall_passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
