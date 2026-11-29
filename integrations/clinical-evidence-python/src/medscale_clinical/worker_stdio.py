# SPDX-License-Identifier: Apache-2.0
"""Offline, bounded JSON-over-stdio worker for governed Rust-to-Python supervision."""

from __future__ import annotations

import json
import os
import pathlib
import sys
from typing import Any

# Under supervised `env_clear()`, bind HOME/USERPROFILE to the ephemeral empty scratch cwd
# so Path.home() defaults inside imported submodules never touch host paths or fail on Windows.
if not os.environ.get("HOME") and not os.environ.get("USERPROFILE"):
    _sandbox_cwd = os.getcwd()
    os.environ["HOME"] = _sandbox_cwd
    os.environ["USERPROFILE"] = _sandbox_cwd

MAX_REQUEST_BYTES = 1_048_576
PKG_DIR = pathlib.Path(__file__).resolve().parent


def _inventory_modules() -> dict[str, Any]:
    py_count = 0
    subpackages: set[str] = set()
    for p in PKG_DIR.rglob("*.py"):
        if "__pycache__" in p.parts:
            continue
        py_count += 1
        rel = p.relative_to(PKG_DIR)
        if len(rel.parts) > 1:
            subpackages.add(rel.parts[0])
    return {
        "package": "medscale_clinical",
        "alias": "medscale",
        "version": "1.0.0",
        "python_modules": py_count,
        "top_subpackages": sorted(subpackages),
    }


def dispatch_request(req: dict[str, Any]) -> dict[str, Any]:
    op = str(req.get("op", "")).strip()
    if op == "ping":
        return {"ok": True, "op": "ping", "version": "1.0.0", "offline": True}
    if op == "capabilities":
        return {
            "ok": True,
            "op": "capabilities",
            "version": "1.0.0",
            "offline": True,
            "quarantined_bridges": ["medcat", "sdcmicro", "extract_msg"],
            "inventory": _inventory_modules(),
        }
    if op == "module_inventory":
        return {"ok": True, "op": "module_inventory", **_inventory_modules()}
    if op == "deidentify":
        from medscale_clinical.core.safety_sweep import safety_sweep

        text = str(req.get("text", ""))
        spans = safety_sweep(text, [])
        return {
            "ok": True,
            "op": "deidentify",
            "span_count": len(spans),
            "labels": sorted(
                {
                    (s.get("label") or s.get("entity", ""))
                    if isinstance(s, dict)
                    else (getattr(s, "label", None) or getattr(s, "entity", ""))
                    for s in spans
                }
            ),
        }
    if op == "clinical_analyze":
        from medscale_clinical.clinical.negation_scope import detect_negation_scopes
        from medscale_clinical.clinical.sections.detect import detect_sections
        from medscale_clinical.clinical.sig_parser import parse_sig

        text = str(req.get("text", ""))
        sections = detect_sections(text)
        scopes = detect_negation_scopes(text)
        sig_raw = req.get("sig")
        sig = parse_sig(str(sig_raw)) if sig_raw else None
        return {
            "ok": True,
            "op": "clinical_analyze",
            "section_count": len(sections),
            "negation_scope_count": len(scopes),
            "sig": sig,
        }
    return {"ok": False, "error": f"unsupported_op:{op}"}


def main() -> int:
    raw = sys.stdin.buffer.read(MAX_REQUEST_BYTES + 1)
    if len(raw) > MAX_REQUEST_BYTES:
        sys.stdout.write(json.dumps({"ok": False, "error": "request_too_large"}) + "\n")
        return 2
    try:
        req = json.loads(raw.decode("utf-8"))
        if not isinstance(req, dict):
            raise ValueError("request must be JSON object")
        resp = dispatch_request(req)
    except Exception as exc:
        sys.stdout.write(json.dumps({"ok": False, "error": str(exc)}) + "\n")
        return 1
    sys.stdout.write(json.dumps(resp, ensure_ascii=True, sort_keys=True) + "\n")
    sys.stdout.flush()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
