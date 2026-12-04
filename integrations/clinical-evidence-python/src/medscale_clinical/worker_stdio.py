# SPDX-License-Identifier: Apache-2.0
"""Offline, bounded JSON-over-stdio worker for governed Rust-to-Python supervision."""

from __future__ import annotations

import dataclasses
import json
import math
import os
import pathlib
import sys
from typing import Any

from medscale_clinical.__about__ import __version__ as SDK_VERSION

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
        "version": SDK_VERSION,
        "python_modules": py_count,
        "top_subpackages": sorted(subpackages),
    }


def _to_jsonable(value: Any) -> Any:
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        return _to_jsonable(dataclasses.asdict(value))
    if isinstance(value, dict):
        return {str(k): _to_jsonable(v) for k, v in value.items()}
    if isinstance(value, (list, tuple, set)):
        return [_to_jsonable(v) for v in value]
    return str(value)


def _require_str(req: dict[str, Any], key: str, *, allow_empty: bool = True) -> str:
    if key not in req or req[key] is None:
        if allow_empty:
            return ""
        raise ValueError(f"{key} is required")
    val = req[key]
    if not isinstance(val, str):
        raise ValueError(f"{key} must be a string")
    if not allow_empty and not val.strip():
        raise ValueError(f"{key} must be non-empty")
    return val


def dispatch_request(req: dict[str, Any]) -> dict[str, Any]:
    op = _require_str(req, "op", allow_empty=False).strip()
    if op == "ping":
        return {"ok": True, "op": "ping", "version": SDK_VERSION, "offline": True}
    if op == "capabilities":
        return {
            "ok": True,
            "op": "capabilities",
            "version": SDK_VERSION,
            "offline": True,
            "quarantined_bridges": ["medcat", "sdcmicro", "extract_msg"],
            "supported_ops": [
                "ping",
                "capabilities",
                "module_inventory",
                "deidentify",
                "clinical_analyze",
                "ucum_normalize",
                "med_reconcile",
                "specialty_extract",
            ],
            "inventory": _inventory_modules(),
        }
    if op == "module_inventory":
        return {"ok": True, "op": "module_inventory", **_inventory_modules()}
    if op == "deidentify":
        from medscale_clinical.core.safety_sweep import safety_sweep

        text = _require_str(req, "text")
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

        text = _require_str(req, "text")
        sections = detect_sections(text)
        scopes = detect_negation_scopes(text)
        sig_raw = req.get("sig")
        if sig_raw is not None and not isinstance(sig_raw, str):
            raise ValueError("sig must be a string")
        sig = parse_sig(sig_raw) if sig_raw else None
        return {
            "ok": True,
            "op": "clinical_analyze",
            "section_count": len(sections),
            "negation_scope_count": len(scopes),
            "sig": sig,
        }
    if op == "ucum_normalize":
        from medscale_clinical.clinical.units import normalize_to

        value = req.get("value")
        if isinstance(value, bool) or not isinstance(value, (int, float, str)):
            raise ValueError("value must be a number or numeric string")
        if isinstance(value, float) and not math.isfinite(value):
            raise ValueError("value must be finite")
        from_unit = _require_str(req, "from_unit", allow_empty=False)
        to_unit = _require_str(req, "to_unit", allow_empty=False)
        res = normalize_to(value, from_unit, to_unit)
        res_json = _to_jsonable(res)
        conv_ok = res_json.get("status") == "ok" if isinstance(res_json, dict) else False
        return {
            "ok": True,
            "op": "ucum_normalize",
            "proposal_only": True,
            "conversion_ok": conv_ok,
            "result": res_json,
        }
    if op == "med_reconcile":
        from medscale_clinical.clinical.med_reconciliation import (
            MEDICATION_RECONCILIATION_ADVISORY,
            reconcile_medications,
        )

        mentions = req.get("mentions", [])
        if not isinstance(mentions, list):
            raise ValueError("mentions must be a JSON array")
        if len(mentions) > 4096:
            raise ValueError("mentions exceeds 4096 items")
        if not all(isinstance(m, dict) for m in mentions):
            raise ValueError("mentions entries must be JSON objects")
        records = reconcile_medications(mentions)
        return {
            "ok": True,
            "op": "med_reconcile",
            "proposal_only": True,
            "advisory": MEDICATION_RECONCILIATION_ADVISORY,
            "reconciled_count": len(records),
            "reconciled": _to_jsonable(records),
        }
    if op == "specialty_extract":
        specialty = _require_str(req, "specialty", allow_empty=False).strip().lower()
        text = _require_str(req, "text")
        if specialty == "radiology":
            from medscale_clinical.clinical.radiology_profile import (
                RADIOLOGY_PROFILE_ADVISORY,
                extract_radiology_profile,
            )

            out = extract_radiology_profile(text)
            advisory = RADIOLOGY_PROFILE_ADVISORY
        elif specialty == "pathology":
            from medscale_clinical.clinical.pathology_profile import (
                PATHOLOGY_RESULT_ADVISORY,
                extract_pathology_profile,
            )

            out = extract_pathology_profile(text)
            advisory = PATHOLOGY_RESULT_ADVISORY
        elif specialty == "discharge":
            from medscale_clinical.clinical.discharge_profile import (
                DISCHARGE_PROFILE_ADVISORY,
                extract_discharge_profile,
            )

            out = extract_discharge_profile(text)
            advisory = DISCHARGE_PROFILE_ADVISORY
        else:
            raise ValueError(f"unsupported_specialty:{specialty}")
        return {
            "ok": True,
            "op": "specialty_extract",
            "specialty": specialty,
            "proposal_only": True,
            "advisory": advisory,
            "profile": _to_jsonable(out),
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
    sys.stdout.write(json.dumps(resp, ensure_ascii=True, sort_keys=True, allow_nan=False) + "\n")
    sys.stdout.flush()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
