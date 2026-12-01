"""Unit tests for ONNX comparative benchmark output parsing."""
from __future__ import annotations

from pathlib import Path
import unittest
from unittest import mock

from scripts.run_comparative_benchmarks import (
    BENCH_LINE_RE,
    SNAPSHOT_LINE_RE,
    STAGES_LINE_RE,
    _summarize_samples_ms,
    run_ort_bench,
)


class ComparativeBenchmarkParserTests(unittest.TestCase):
    def test_regexes_parse_release_harness_markers(self):
        snap = (
            "SNAPSHOT_EVIDENCE repo=OpenMed/OpenMed-NER-DiseaseDetect-ElectraMed-33M-v1-onnx-android "
            "revision=54c9cc119d325ddad23300a1e9108bafa9643a06 "
            "pack=hf-openmed-ner-diseasedetect-electramed-33m-v1-onnx-android-static128 "
            "prepare_ms=1900 warm_run_ms=85"
        )
        stages = "PREPARE_STAGES load_ms=420 typed_and_decluttered_ms=610 optimized_ms=540 runnable_ms=330"
        bench = (
            "BENCH_SUMMARY repo=OpenMed/OpenMed-NER-DiseaseDetect-ElectraMed-33M-v1-onnx-android "
            "threads=8 iters=25 min_ms=61.200 p50_ms=68.450 mean_ms=70.112 p95_ms=81.300 max_ms=89.010"
        )
        self.assertEqual(SNAPSHOT_LINE_RE.search(snap).group(4), "1900")
        self.assertEqual(STAGES_LINE_RE.search(stages).group(4), "330")
        m = BENCH_LINE_RE.search(bench)
        self.assertIsNotNone(m)
        self.assertEqual(m.group(2), "8")
        self.assertEqual(m.group(5), "68.450")

    def test_summarize_samples_ms(self):
        stats = _summarize_samples_ms([10.0, 20.0, 30.0, 40.0, 50.0])
        self.assertEqual(stats["iters"], 5)
        self.assertEqual(stats["min_ms"], 10.0)
        self.assertEqual(stats["p50_ms"], 30.0)
        self.assertEqual(stats["mean_ms"], 30.0)
        self.assertEqual(stats["p95_ms"], 50.0)
        self.assertEqual(stats["max_ms"], 50.0)

    def test_run_ort_bench_invokes_python_and_parses_json(self):
        sample = {"onnxruntime_version": "1.32.0", "runs": [{"threads": 8, "prepare_ms": 110.2}]}
        fake_proc = mock.Mock(stdout=str(sample).replace("'", '"'))
        with mock.patch("scripts.run_comparative_benchmarks.subprocess.run", return_value=fake_proc) as run_mock:
            out = run_ort_bench(
                ort_python=Path("ort-python"),
                snapshot_dir=Path("snap"),
                onnx_file="model.onnx",
                sample_text="hello",
                iters=10,
                threads=[8, 1],
            )
        run_mock.assert_called_once()
        self.assertEqual(out["onnxruntime_version"], "1.32.0")
        self.assertEqual(out["runs"][0]["threads"], 8)


if __name__ == "__main__":
    unittest.main()
