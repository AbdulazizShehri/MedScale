#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Scan isolated Linux XDG / WebKitGTK / temp locations for WebView storage residue & canaries."""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import tempfile
from pathlib import Path
from typing import Any

CATEGORIES = {
    "cookies": re.compile(r"(cookie|cookies\.sqlite)", re.IGNORECASE),
    "local_storage": re.compile(r"(localstorage|local_storage|\.localstorage)", re.IGNORECASE),
    "indexeddb": re.compile(r"(indexeddb|idb)", re.IGNORECASE),
    "session_storage": re.compile(r"(sessionstorage|session_storage)", re.IGNORECASE),
    "cache": re.compile(r"(httpcache|mediacache|networkcache|webcache|webkitcache|cache\.db)", re.IGNORECASE),
    "crash_artifacts": re.compile(r"(\.dmp|core\.|crashpad|minidump|backtrace)", re.IGNORECASE),
}

# tauri-runtime-wry initializes a default WryWebContext before wry switches to WebContext::new_ephemeral(),
# which writes a single <=64-byte WebKitCache/Version <N>/salt hash-salt file containing no session data.
WEBKIT_INIT_SALT_RE = re.compile(r"(^|[/\\])webkitcache[/\\]version\s+\d+[/\\]salt$", re.IGNORECASE)
WEBKIT_INIT_SALT_MAX_BYTES = 64

CANARY_PATTERNS = (
    b"synthetic-subject-",
    b"medscale.synthetic.canary",
    b"medscale.project",
)


def scan_linux_roots(
    roots: list[Path],
    *,
    max_file_bytes: int = 8 * 1024 * 1024,
) -> dict[str, Any]:
    """Read-only aggregate scan reporting only counts (no paths or contents leaked)."""
    counts = {name: 0 for name in CATEGORIES}
    canary_hits = 0
    webkit_init_salt = 0
    matched_category_samples: list[dict[str, Any]] = []
    files_examined = 0
    bytes_examined = 0
    total_bytes = 0
    truncated_files = 0
    unreadable_files = 0
    roots_present = 0

    for root in roots:
        if not root.exists() or root.is_symlink() or not root.is_dir():
            continue
        roots_present += 1

        def _on_walk_error(_err: OSError) -> None:
            nonlocal unreadable_files
            unreadable_files += 1

        for current, dirs, filenames in os.walk(root, followlinks=False, onerror=_on_walk_error):
            dirs[:] = [d for d in dirs if not (Path(current) / d).is_symlink()]
            for fname in filenames:
                fpath = Path(current) / fname
                if fpath.is_symlink() or not fpath.is_file():
                    continue
                rel = str(fpath.relative_to(root))
                files_examined += 1
                file_canary_hits = 1 if any(pat.decode("ascii") in fname.lower() for pat in CANARY_PATTERNS) else 0
                size = 0
                unreadable = False
                try:
                    size = fpath.stat().st_size
                    total_bytes += size
                    read_len = min(size, max_file_bytes)
                    if size > max_file_bytes:
                        truncated_files += 1
                    with fpath.open("rb") as fh:
                        chunk = fh.read(read_len).lower()
                    bytes_examined += len(chunk)
                    if any(pat in chunk for pat in CANARY_PATTERNS):
                        file_canary_hits += 1
                except OSError:
                    unreadable = True
                    unreadable_files += 1

                canary_hits += file_canary_hits
                if (
                    WEBKIT_INIT_SALT_RE.search(rel)
                    and not unreadable
                    and size <= WEBKIT_INIT_SALT_MAX_BYTES
                    and file_canary_hits == 0
                ):
                    webkit_init_salt += 1
                    continue

                for cat, pat in CATEGORIES.items():
                    if pat.search(rel):
                        counts[cat] += 1
                        if len(matched_category_samples) < 10:
                            matched_category_samples.append(
                                {
                                    "category": cat,
                                    "rel": rel.replace("\\", "/"),
                                    "bytes": size,
                                }
                            )

    return {
        "schema": "medscale.linux-webview-scan.v1",
        "roots_present": roots_present,
        "files_examined": files_examined,
        "bytes_examined": bytes_examined,
        "total_bytes": total_bytes,
        "truncated_files": truncated_files,
        "unreadable_files": unreadable_files,
        "webkit_init_salt": webkit_init_salt,
        "categories": counts,
        "canary_hits": canary_hits,
        "matched_category_samples": matched_category_samples,
    }


def verify_positive_control() -> bool:
    """Prove the scanner detects intentionally planted cookies, storage, crash, and canary markers."""
    tmp = Path(tempfile.mkdtemp(prefix="medscale-wk-posctl-"))
    try:
        (tmp / "cookies").mkdir(parents=True, exist_ok=True)
        (tmp / "cookies" / "Cookies.sqlite").write_bytes(b"sqlite synthetic-subject-posctl")
        (tmp / "localstorage").mkdir(parents=True, exist_ok=True)
        (tmp / "localstorage" / "medscale.localstorage").write_bytes(b"medscale.synthetic.canary")
        (tmp / "indexeddb").mkdir(parents=True, exist_ok=True)
        (tmp / "indexeddb" / "db.bin").write_bytes(b"idb payload")
        (tmp / "sessionstorage").mkdir(parents=True, exist_ok=True)
        (tmp / "sessionstorage" / "sess.bin").write_bytes(b"session")
        (tmp / "crash").mkdir(parents=True, exist_ok=True)
        (tmp / "crash" / "crash.dmp").write_bytes(b"dmp")
        (tmp / "WebKitCache").mkdir(parents=True, exist_ok=True)
        (tmp / "WebKitCache" / "entry").write_bytes(b"cached-response-bytes")
        res = scan_linux_roots([tmp])
        return (
            res["files_examined"] == 6
            and res["canary_hits"] >= 2
            and res["categories"]["cookies"] >= 1
            and res["categories"]["local_storage"] >= 1
            and res["categories"]["indexeddb"] >= 1
            and res["categories"]["session_storage"] >= 1
            and res["categories"]["crash_artifacts"] >= 1
            and res["categories"]["cache"] >= 1
        )
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description="Scan Linux WebKitGTK / XDG roots for residue.")
    parser.add_argument("--root", action="append", default=[], help="Directory root to scan.")
    parser.add_argument("--output", default="", help="Optional JSON report path.")
    parser.add_argument("--assert-clean", action="store_true", help="Exit non-zero if residue/canaries exist.")
    args = parser.parse_args()

    positive_control = verify_positive_control()
    scan = scan_linux_roots([Path(p) for p in args.root])
    scan["positive_control_pass"] = positive_control

    if args.output:
        out = Path(args.output)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(scan, indent=2), encoding="utf-8")

    print(json.dumps(scan))
    if not positive_control:
        return 1
    if args.assert_clean:
        cat_sum = sum(scan["categories"].values())
        if (
            scan["canary_hits"] > 0
            or cat_sum > 0
            or scan["unreadable_files"] > 0
            or scan["truncated_files"] > 0
        ):
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
