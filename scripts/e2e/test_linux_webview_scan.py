# SPDX-License-Identifier: Apache-2.0
"""Deterministic tests for Linux WebKitGTK / XDG residue scanner & positive controls."""

from __future__ import annotations

import importlib.util
import shutil
import tempfile
import unittest
from pathlib import Path

_MOD_PATH = Path(__file__).resolve().parent / "linux-webview-scan.py"
_SPEC = importlib.util.spec_from_file_location("linux_webview_scan", _MOD_PATH)
assert _SPEC and _SPEC.loader
_MOD = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(_MOD)


class LinuxWebviewScanTests(unittest.TestCase):
    def test_positive_control_detects_all_residue_categories_and_canaries(self) -> None:
        self.assertTrue(_MOD.verify_positive_control())

    def test_clean_empty_roots_report_zero_residue(self) -> None:
        tmp = Path(tempfile.mkdtemp(prefix="medscale-wk-clean-"))
        try:
            (tmp / "org.medscale.desktop.preview").mkdir(parents=True)
            (tmp / "org.medscale.desktop.preview" / "vault.sealed").write_bytes(b"encrypted-ciphertext")
            report = _MOD.scan_linux_roots([tmp])
            self.assertEqual(report["files_examined"], 1)
            self.assertEqual(report["canary_hits"], 0)
            self.assertEqual(sum(report["categories"].values()), 0)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_detects_canary_in_filename_and_contents(self) -> None:
        tmp = Path(tempfile.mkdtemp(prefix="medscale-wk-canary-"))
        try:
            (tmp / "synthetic-subject-001.txt").write_bytes(b"benign")
            (tmp / "neutral.dat").write_bytes(b"blob medscale.synthetic.canary tail")
            report = _MOD.scan_linux_roots([tmp])
            self.assertGreaterEqual(report["canary_hits"], 2)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_oversized_file_is_recorded_truncated_for_fail_closed_gate(self) -> None:
        tmp = Path(tempfile.mkdtemp(prefix="medscale-wk-trunc-"))
        try:
            (tmp / "big.dat").write_bytes(b"a" * 1024)
            report = _MOD.scan_linux_roots([tmp], max_file_bytes=128)
            self.assertEqual(report["truncated_files"], 1)
            self.assertEqual(report["bytes_examined"], 128)
            self.assertEqual(report["total_bytes"], 1024)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_webkitcache_directory_is_flagged_as_cache_residue(self) -> None:
        tmp = Path(tempfile.mkdtemp(prefix="medscale-wk-cache-"))
        try:
            (tmp / "WebKitCache").mkdir(parents=True)
            (tmp / "WebKitCache" / "entry").write_bytes(b"opaque")
            report = _MOD.scan_linux_roots([tmp])
            self.assertGreaterEqual(report["categories"]["cache"], 1)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()
