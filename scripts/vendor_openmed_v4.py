#!/usr/bin/env python3
"""Deterministic, AST/token-safe full ecosystem source transplant from pinned OpenMed v4.0.0.

Preserves the curated clinical-evidence files in `integrations/clinical-evidence-python/`
while transplanting the full eligible Apache-2.0 OpenMed v4.0.0 Python package tree into
`src/medscale_clinical/` plus the `medscale` compatibility alias (`src/medscale/`),
quarantining copyleft/non-OSI bridges (`medcat`, `sdcmicro`, `extract-msg`), guarding optional
third-party imports behind zero-dependency lazy stubs (`_optional_deps`), compiling YAML tables
into JSON for pure-stdlib execution, and providing `worker_stdio.py` for supervised stdio bridge
calls from Rust Core.
"""

from __future__ import annotations

import argparse
import ast
import hashlib
import io
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tokenize

PINNED_OPENMED_COMMIT = "5b79cae5df6bc22b0fcdc799be480ee4ffc23c57"
PINNED_AGENT_COMMIT = "ded6e57b5b93cb6dc849c8639662b381179697c7"
PORT_DATE = "2026-11-29"

PRESERVE_EXISTING_REL = frozenset(
    {
        "core/audit.py",
        "core/iso_temporal.py",
        "clinical/__init__.py",
        "clinical/citation_boundaries.py",
        "clinical/citation_minimality.py",
        "clinical/citation_ordering.py",
        "clinical/claim_conflicts.py",
        "clinical/claim_integrity.py",
        "clinical/decision_support.py",
        "clinical/evidence_coverage.py",
        "clinical/evidence_recency.py",
        "clinical/evidence_span_audit.py",
        "clinical/evidence_table.py",
        "clinical/lab_reference_ranges.py",
        "clinical/lexicons/clinical_norm.py",
        "clinical/nli_batch_plan.py",
        "clinical/nli_gate.py",
        "clinical/nli_hypothesis_guard.py",
        "clinical/nli_labels.py",
        "clinical/nli_numeric_precheck.py",
        "clinical/nli_premise_window.py",
        "clinical/output_use_policy.py",
        "clinical/refusal_taxonomy.py",
        "clinical/review_queue_sla.py",
        "clinical/review_state_machine.py",
        "clinical/sdoh_completeness.py",
        "clinical/sdoh_sensitive_use.py",
        "clinical/summary_citations.py",
        "clinical/summary_demographic_minimizer.py",
        "clinical/summary_empty_evidence.py",
        "clinical/summary_length_budget.py",
        "clinical/summary_omission_budget.py",
        "clinical/summary_output_normalizer.py",
        "clinical/summary_profiles.py",
        "clinical/summary_retry_control.py",
        "clinical/summary_section_plan.py",
        "clinical/uncertainty_disclosure.py",
        "clinical/uncertainty_sources.py",
        "clinical/units/__init__.py",
        "clinical/units/convert.py",
        "clinical/units/ucum.py",
    }
)

MEDSPACY_ATTRIBUTION_HEADER = (
    "# Third-party attribution: Assertion, negation, temporality, and experiencer rules\n"
    "# include patterns adapted from medspaCy ConText (https://github.com/medspacy/medspacy,\n"
    f"# Apache-2.0), retrieved via OpenMed@{PINNED_OPENMED_COMMIT[:8]} and ported on {PORT_DATE}.\n"
    "# Local modifications: namespace renamed to medscale_clinical and offline stdlib loader binding.\n"
)

MEDSPACY_TARGETS = frozenset(
    {
        "openmed/clinical/context.py",
        "openmed/clinical/negation_scope.py",
        "openmed/clinical/experiencer.py",
        "openmed/clinical/lexicons/context_cues.py",
        "openmed/clinical/data/context_rules.yaml",
    }
)

QUARANTINED_BRIDGES = frozenset(
    {
        "openmed/interop/bridges/medcat.py",
        "openmed/interop/bridges/sdcmicro.py",
    }
)

PROTO_GENERATED_TARGETS = frozenset(
    {
        "openmed/service/proto/generated/kserve_v2_pb2.py",
        "openmed/service/proto/generated/openmed_pb2.py",
        "openmed/service/proto/generated/openmed_pb2_grpc.py",
    }
)

SKIP_DATA_FILES = frozenset(
    {
        "openmed/eval/fixtures/openphi_vision_v1/IBMPlexMono-Regular.ttf",
        "openmed/eval/fixtures/openphi_vision_v1/IBM-Plex-OFL.txt",
        "openmed/eval/fixtures/edge_identity.onnx.b64",
    }
)

EXTRA_FOR_PACKAGE = {
    "anyio": "service",
    "coremltools": "coreml",
    "cryptography": "service",
    "duckdb": "interop",
    "faker": "faker",
    "fastapi": "service",
    "google": "service",
    "graphql": "service",
    "grpc": "service",
    "grpc_health": "service",
    "httpx": "service",
    "jieba": "multimodal",
    "markdown_it": "multimodal",
    "mlx": "mlx",
    "mlx_lm": "mlx",
    "numpy": "torch",
    "onnxruntime": "onnx",
    "openpyxl": "multimodal",
    "pandas": "eval",
    "PIL": "multimodal",
    "polars": "eval",
    "pydantic": "service",
    "pydicom": "multimodal",
    "pysbd": "multimodal",
    "rich": "service",
    "starlette": "service",
    "strawberry": "service",
    "torch": "torch",
    "typer": "service",
}

YAML_COMPAT_SOURCE = '''# SPDX-License-Identifier: Apache-2.0
"""Minimal stdlib YAML-subset loader for offline vendored clinical data files."""

from __future__ import annotations

import json
from typing import Any


def _parse_scalar(raw: str) -> Any:
    s = raw.strip()
    if not s or s in {"null", "Null", "NULL", "~"}:
        return None
    if s in {"true", "True", "TRUE"}:
        return True
    if s in {"false", "False", "FALSE"}:
        return False
    if (s.startswith('"') and s.endswith('"')) or (s.startswith("'") and s.endswith("'")):
        return s[1:-1]
    if s.startswith("[") and s.endswith("]"):
        try:
            return json.loads(s)
        except Exception:
            inner = s[1:-1].strip()
            return [_parse_scalar(x) for x in inner.split(",")] if inner else []
    try:
        return int(s)
    except ValueError:
        pass
    try:
        return float(s)
    except ValueError:
        return s


def safe_load(stream: Any) -> Any:
    text = stream.read() if hasattr(stream, "read") else str(stream)
    stripped = text.lstrip()
    if stripped.startswith("{") or stripped.startswith("["):
        return json.loads(text)
    lines = []
    for raw in text.splitlines():
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        indent = len(raw) - len(raw.lstrip(" "))
        lines.append((indent, raw.strip()))
    if not lines:
        return None

    def parse_block(idx: int, min_indent: int) -> tuple[Any, int]:
        is_list = lines[idx][1].startswith("- ") or lines[idx][1] == "-"
        if is_list:
            out: list[Any] = []
            cur_indent = lines[idx][0]
            while idx < len(lines) and lines[idx][0] == cur_indent and (
                lines[idx][1].startswith("- ") or lines[idx][1] == "-"
            ):
                item_str = lines[idx][1][2:].strip() if lines[idx][1].startswith("- ") else ""
                idx += 1
                if not item_str:
                    val, idx = parse_block(idx, cur_indent + 1)
                    out.append(val)
                elif ":" in item_str and not (item_str.startswith('"') or item_str.startswith("'")):
                    k, v = item_str.split(":", 1)
                    d = {k.strip(): _parse_scalar(v) if v.strip() else None}
                    if not v.strip() and idx < len(lines) and lines[idx][0] > cur_indent + 1:
                        d[k.strip()], idx = parse_block(idx, cur_indent + 2)
                    while idx < len(lines) and lines[idx][0] >= cur_indent + 2 and not lines[idx][1].startswith("- "):
                        sub_k, sub_v = lines[idx][1].split(":", 1)
                        sub_indent = lines[idx][0]
                        idx += 1
                        if sub_v.strip():
                            d[sub_k.strip()] = _parse_scalar(sub_v)
                        elif idx < len(lines) and lines[idx][0] > sub_indent:
                            d[sub_k.strip()], idx = parse_block(idx, sub_indent + 1)
                        else:
                            d[sub_k.strip()] = {}
                    out.append(d)
                else:
                    out.append(_parse_scalar(item_str))
            return out, idx
        mapping: dict[str, Any] = {}
        cur_indent = lines[idx][0]
        while idx < len(lines) and lines[idx][0] == cur_indent and not lines[idx][1].startswith("- "):
            if ":" not in lines[idx][1]:
                idx += 1
                continue
            k, v = lines[idx][1].split(":", 1)
            key = k.strip().strip('"').strip("'")
            idx += 1
            if v.strip():
                mapping[key] = _parse_scalar(v)
            elif idx < len(lines) and lines[idx][0] > cur_indent:
                mapping[key], idx = parse_block(idx, cur_indent + 1)
            else:
                mapping[key] = {}
        return mapping, idx

    result, _ = parse_block(0, 0)
    return result


class YAMLError(ValueError):
    pass


class MappingNode:
    pass


class SafeDumper:
    pass


class _BaseResolver:
    DEFAULT_MAPPING_TAG = "tag:yaml.org,2002:map"


class _ResolverNS:
    BaseResolver = _BaseResolver


resolver = _ResolverNS()


class SafeLoader:
    @classmethod
    def add_constructor(cls, _tag: Any, _ctor: Any) -> None:
        return None

    def construct_object(self, node: Any, deep: bool = False) -> Any:
        return node


def load(stream: Any, Loader: Any = None) -> Any:
    return safe_load(stream)


def safe_dump(data: Any, stream: Any = None, **_kw: Any) -> str | None:
    out = json.dumps(data, indent=2, default=str)
    if stream is not None:
        stream.write(out)
        return None
    return out
'''

OPTIONAL_DEPS_SOURCE = '''# SPDX-License-Identifier: Apache-2.0
"""Lazy zero-dependency import guard for optional runtime extras."""

from __future__ import annotations

from typing import Any


class OptionalDependencyError(ImportError):
    """Raised when an optional integration extra is invoked without being installed."""

    def __init__(self, package: str, symbol: str = "", extra: str = "") -> None:
        target = f"{package}.{symbol}" if symbol else package
        hint = f'pip install "medscale-clinical-evidence[{extra}]"' if extra else f"pip install {package}"
        super().__init__(f"Optional dependency `{target}` is not installed. Install with: {hint}")
        self.package = package
        self.symbol = symbol
        self.extra = extra


class _OptionalStubBase:
    """Fallback base class for optional framework subclasses evaluated at runtime."""

    def __init__(self, *args: Any, **kwargs: Any) -> None:
        meta = getattr(type(self), "__medscale_optional_meta__", ("optional", "", ""))
        raise OptionalDependencyError(meta[0], meta[1], meta[2])

    def __class_getitem__(cls, _item: Any) -> type[_OptionalStubBase]:
        return cls


class _LazyOptionalProxy:
    """Import-time placeholder for optional frameworks, decorators, and base classes."""

    def __init__(self, package: str, symbol: str = "", extra: str = "") -> None:
        self._package = package
        self._symbol = symbol
        self._extra = extra

    def __repr__(self) -> str:
        return f"<OptionalDependencyProxy {self._package}:{self._symbol}>"

    def __getattr__(self, item: str) -> Any:
        if item.startswith("__") and item.endswith("__"):
            raise AttributeError(item)
        nxt = f"{self._symbol}.{item}" if self._symbol else item
        return _LazyOptionalProxy(self._package, nxt, self._extra)

    def __mro_entries__(self, _bases: tuple[Any, ...]) -> tuple[type[Any], ...]:
        attrs = {"__medscale_optional_meta__": (self._package, self._symbol, self._extra)}
        return (type(f"OptionalStub_{self._package}_{self._symbol.replace('.', '_')}", (_OptionalStubBase,), attrs),)

    def __getitem__(self, _item: Any) -> _LazyOptionalProxy:
        return self

    def __or__(self, other: Any) -> Any:
        return other

    def __ror__(self, other: Any) -> Any:
        return other

    def __call__(self, *args: Any, **kwargs: Any) -> Any:
        if len(args) == 1 and not kwargs and (isinstance(args[0], type) or callable(args[0])):
            return args[0]
        return _LazyOptionalProxy(self._package, self._symbol, self._extra)


def optional_symbol(package: str, symbol: str = "", extra: str = "") -> _LazyOptionalProxy:
    return _LazyOptionalProxy(package, symbol, extra)
'''

QUARANTINE_SOURCE = '''# SPDX-License-Identifier: Apache-2.0
"""Quarantine error and fail-closed boundary for copyleft/non-OSI upstream bridges."""

from __future__ import annotations

QUARANTINE_CODE = "BLOCKED_EXTERNAL_RIGHTS"


class QuarantinedBridgeError(RuntimeError):
    """Raised when a license-quarantined external bridge is invoked."""

    code = QUARANTINE_CODE
'''

MEDCAT_QUARANTINE_STUB = '''# SPDX-License-Identifier: Apache-2.0
"""Quarantined placeholder for MedCAT (Elastic License 2.0)."""

from __future__ import annotations

from medscale_clinical._quarantine import QuarantinedBridgeError

LICENSE_ENV_VAR = "MEDSCALE_ACCEPT_MEDCAT_LICENSE"
LICENSE_NOTICE = (
    "BLOCKED_EXTERNAL_RIGHTS: MedCAT/CogStack is licensed under Elastic License 2.0 "
    "(non-OSI) and is permanently quarantined out of MedScale distributions."
)


class MedCATLicenseNotAcknowledgedError(QuarantinedBridgeError):
    pass


class MedCATBridgeError(QuarantinedBridgeError):
    pass


def license_acknowledged(*_args, **_kwargs) -> bool:
    return False


def ensure_license_acknowledged(*_args, **_kwargs) -> None:
    raise MedCATLicenseNotAcknowledgedError(LICENSE_NOTICE)


def extract_medcat_concepts(*_args, **_kwargs):
    raise MedCATBridgeError(LICENSE_NOTICE)


def attach_medcat_codes(*_args, **_kwargs):
    raise MedCATBridgeError(LICENSE_NOTICE)
'''

SDCMICRO_QUARANTINE_STUB = '''# SPDX-License-Identifier: Apache-2.0
"""Quarantined placeholder for sdcMicro (GPL-2.0)."""

from __future__ import annotations

from medscale_clinical._quarantine import QuarantinedBridgeError

LICENSE_ACKNOWLEDGEMENT_ENV = "MEDSCALE_ACCEPT_SDCMICRO_LICENSE"
GPL_NOTICE = (
    "BLOCKED_EXTERNAL_RIGHTS: sdcMicro is licensed under GPL-2.0 and is permanently "
    "quarantined out of MedScale distributions."
)

__all__ = [
    "GPL_NOTICE",
    "LICENSE_ACKNOWLEDGEMENT_ENV",
    "SDCMicroBridgeError",
    "SDCMicroLicenseError",
    "SDCMicroUnavailableError",
    "run_sdcmicro",
    "sdcmicro_risk_report",
]


class SDCMicroBridgeError(QuarantinedBridgeError):
    pass


class SDCMicroLicenseError(QuarantinedBridgeError):
    pass


class SDCMicroUnavailableError(QuarantinedBridgeError):
    pass


def run_sdcmicro(*_args, **_kwargs):
    raise SDCMicroLicenseError(GPL_NOTICE)


def sdcmicro_risk_report(*_args, **_kwargs):
    raise SDCMicroLicenseError(GPL_NOTICE)
'''

WORKER_STDIO_SOURCE = r'''# SPDX-License-Identifier: Apache-2.0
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
'''

MEDSCALE_ALIAS_SOURCE = '''# SPDX-License-Identifier: Apache-2.0
"""Compatibility namespace `medscale` aliasing `medscale_clinical` v1.0.0."""

from __future__ import annotations

import importlib
import importlib.abc
import importlib.util
import sys
from typing import Any

import medscale_clinical as _impl

__version__ = getattr(_impl, "__version__", "1.0.0")


class _MedScaleAliasFinder(importlib.abc.MetaPathFinder):
    """Redirect `medscale.<submod>` imports to `medscale_clinical.<submod>` seamlessly."""

    def find_spec(self, fullname: str, path: Any = None, target: Any = None):
        if not fullname.startswith("medscale."):
            return None
        mapped = "medscale_clinical." + fullname.removeprefix("medscale.")
        real_spec = importlib.util.find_spec(mapped)
        if real_spec is None:
            return None
        is_pkg = real_spec.submodule_search_locations is not None
        loader = _MedScaleAliasLoader(mapped)
        spec = importlib.util.spec_from_loader(fullname, loader, is_package=is_pkg)
        if spec is not None and is_pkg and real_spec.submodule_search_locations is not None:
            spec.submodule_search_locations = list(real_spec.submodule_search_locations)
        return spec


class _MedScaleAliasLoader(importlib.abc.Loader):
    def __init__(self, target_name: str) -> None:
        self._target = target_name

    def create_module(self, spec):
        mod = importlib.import_module(self._target)
        sys.modules[spec.name] = mod
        return mod

    def exec_module(self, module) -> None:
        return None


if not any(isinstance(f, _MedScaleAliasFinder) for f in sys.meta_path):
    sys.meta_path.insert(0, _MedScaleAliasFinder())


def __getattr__(name: str) -> Any:
    return getattr(_impl, name)
'''

_HF_PRESERVE_RE = re.compile(
    r"(https?://\S+|OpenMed/[^\s\"'`,\)]+|huggingface\.co/OpenMed[^\s\"'`,\)]*|"
    r"openmed-calendar-table|"
    r"maziyarpanahi/openmed|github\.com/maziyarpanahi/openmed|"
    r"openmed\.life|medspacy|hijridate|py-nepali|arx-deidentifier|sdcTools|"
    r"Copyright\s*\([cC]\)|SPDX-License-Identifier)",
    re.IGNORECASE,
)


def rewrite_string_literal(lit: str) -> str:
    protected: list[str] = []

    def _stash(m: re.Match[str]) -> str:
        idx = len(protected)
        protected.append(m.group(0))
        return f"__MEDSCALE_KEEP_{idx}__"

    safe = _HF_PRESERVE_RE.sub(_stash, lit)
    safe = safe.replace('"OpenMed/"', '"__KEEP_HF_PREFIX__/"').replace("'OpenMed/'", "'__KEEP_HF_PREFIX__/'")
    safe = re.sub(
        r"\bopenmed\.(?=(?:[a-zA-Z_][a-zA-Z0-9_]*))",
        "medscale_clinical.",
        safe,
    )
    if safe in ('"openmed"', "'openmed'"):
        safe = safe.replace("openmed", "medscale_clinical")
    safe = re.sub(r"\bopenmed\b", "medscale", safe)
    safe = re.sub(r"\bOpenMed\b", "MedScale", safe)
    safe = re.sub(r"\bOPENMED_", "MEDSCALE_", safe)
    safe = safe.replace("openmed://", "medscale://")
    safe = safe.replace("openmed-", "medscale-")
    safe = safe.replace("openmed_", "medscale_")
    safe = safe.replace('"__KEEP_HF_PREFIX__/"', '"OpenMed/"').replace("'__KEEP_HF_PREFIX__/'", "'OpenMed/'")
    for idx, orig in enumerate(protected):
        safe = safe.replace(f"__MEDSCALE_KEEP_{idx}__", orig)
    return safe


def wrap_optional_imports_in_source(src: str, rel_path: str) -> str:
    """Wrap top-level optional 3p imports (excluding yaml -> _yaml_compat) in try/except stubs."""
    if rel_path in PROTO_GENERATED_TARGETS:
        # Proto generated code calls protobuf descriptor builder at top-level import time.
        lines = src.splitlines(keepends=True)
        insert_idx = 0
        for idx, line in enumerate(lines):
            if line.strip() and not line.lstrip().startswith(("#", '"""', "'''")):
                insert_idx = idx
                break
        head = "".join(lines[:insert_idx])
        body = "".join(lines[insert_idx:])
        indented = "".join(("    " + l if l.strip() else l) for l in body.splitlines(keepends=True))
        return (
            head
            + "from medscale_clinical._optional_deps import optional_symbol as _optional_symbol\n"
            + "try:\n"
            + indented
            + "\nexcept ImportError:\n"
            + '    DESCRIPTOR = _optional_symbol("google.protobuf", "DESCRIPTOR", extra="service")\n'
            + '    _globals = _optional_symbol("google.protobuf", "globals", extra="service")\n'
            + '    def __getattr__(name: str):\n'
            + '        return _optional_symbol("google.protobuf", name, extra="service")\n'
        )

    stdlib = set(getattr(sys, "stdlib_module_names", set())) | {"__future__", "typing_extensions", "openmed", "yaml"}
    tree = ast.parse(src)
    lines = src.splitlines(keepends=True)
    replacements: list[tuple[int, int, str]] = []
    needs_helper = False

    for node in tree.body:
        if node.col_offset != 0:
            continue
        if isinstance(node, ast.Import):
            ext = [a for a in node.names if a.name.split(".")[0] not in stdlib]
            if not ext:
                continue
            needs_helper = True
            start = node.lineno - 1
            end = node.end_lineno or node.lineno
            orig_block = "".join(lines[start:end])
            indented = "".join(("    " + l if l.strip() else l) for l in orig_block.splitlines(keepends=True))
            if not indented.endswith("\n"):
                indented += "\n"
            fallbacks = []
            for a in node.names:
                root = a.name.split(".")[0]
                bound = a.asname or root
                extra = EXTRA_FOR_PACKAGE.get(root, "")
                fallbacks.append(f'    {bound} = _optional_symbol("{a.name}", "", extra="{extra}")\n')
            replacements.append((start, end, "try:\n" + indented + "except ImportError:\n" + "".join(fallbacks)))
        elif isinstance(node, ast.ImportFrom) and node.level == 0 and node.module:
            root = node.module.split(".")[0]
            if root in stdlib:
                continue
            needs_helper = True
            start = node.lineno - 1
            end = node.end_lineno or node.lineno
            orig_block = "".join(lines[start:end])
            indented = "".join(("    " + l if l.strip() else l) for l in orig_block.splitlines(keepends=True))
            if not indented.endswith("\n"):
                indented += "\n"
            extra = EXTRA_FOR_PACKAGE.get(root, "")
            fallbacks = []
            for a in node.names:
                bound = a.asname or a.name
                fallbacks.append(f'    {bound} = _optional_symbol("{node.module}", "{a.name}", extra="{extra}")\n')
            replacements.append((start, end, "try:\n" + indented + "except ImportError:\n" + "".join(fallbacks)))

    if not needs_helper:
        return src

    for start, end, rep in sorted(replacements, reverse=True):
        lines[start:end] = [rep]

    # Insert _optional_symbol import right after docstring / __future__ imports
    insert_at = 0
    for i, node in enumerate(tree.body):
        if i == 0 and isinstance(node, ast.Expr) and isinstance(node.value, ast.Constant) and isinstance(node.value.value, str):
            insert_at = max(insert_at, node.end_lineno or node.lineno)
        elif isinstance(node, ast.ImportFrom) and node.module == "__future__":
            insert_at = max(insert_at, node.end_lineno or node.lineno)
        else:
            break
    # Note: line indices shifted only AFTER first replacement, which is below __future__
    out = "".join(lines[:insert_at]) + "from medscale_clinical._optional_deps import optional_symbol as _optional_symbol\n" + "".join(lines[insert_at:])
    return out


def sanitize_copyleft_references(src: str, rel_path: str) -> str:
    if rel_path == "openmed/multimodal/email.py":
        pat = re.compile(
            r"def _ensure_msg_available\(\) -> None:.*?def _document_from_message\(",
            re.DOTALL,
        )
        rep = (
            "def _ensure_msg_available() -> None:\n"
            "    from medscale_clinical._quarantine import QuarantinedBridgeError\n"
            '    raise QuarantinedBridgeError("BLOCKED_EXTERNAL_RIGHTS: Outlook .msg extract-msg bridge (GPL-3.0) is quarantined; only RFC-5322 .eml is supported.")\n\n\n'
            "def _convert_msg_to_eml_bytes(payload: bytes) -> bytes:\n"
            "    _ensure_msg_available()\n"
            '    return b""\n\n\n'
            "def _document_from_message("
        )
        src = pat.sub(rep, src)
    return src


def transform_python_source(src: str, rel_path: str) -> str:
    src = sanitize_copyleft_references(src, rel_path)
    src = wrap_optional_imports_in_source(src, rel_path)

    out_tokens = []
    reader = io.StringIO(src).readline
    for tok in tokenize.generate_tokens(reader):
        tok_type, tok_str, start, end, line = tok
        if tok_type == tokenize.NAME:
            if tok_str == "openmed":
                tok_str = "medscale_clinical"
            elif "OpenMed" in tok_str:
                tok_str = tok_str.replace("OpenMed", "MedScale")
            elif tok_str.startswith("OPENMED_"):
                tok_str = "MEDSCALE_" + tok_str[len("OPENMED_") :]
        elif tok_type == tokenize.STRING:
            prefix = tok_str.split('"', 1)[0].split("'", 1)[0].lower()
            if rel_path not in PROTO_GENERATED_TARGETS or "b" not in prefix:
                tok_str = rewrite_string_literal(tok_str)
        elif tok_type == tokenize.COMMENT:
            tok_str = rewrite_string_literal(tok_str)
        out_tokens.append((tok_type, tok_str, start, end, line))

    transformed = tokenize.untokenize(out_tokens)
    transformed = re.sub(
        r"^(\s*)import yaml\b.*$",
        r"\1from medscale_clinical import _yaml_compat as yaml",
        transformed,
        flags=re.MULTILINE,
    )
    transformed = re.sub(
        r"^from faker\.providers import BaseProvider\s*$",
        "try:\n    from faker.providers import BaseProvider\nexcept ImportError:\n    class BaseProvider:\n        pass\n",
        transformed,
        flags=re.MULTILINE,
    )
    for rname in (
        "data/context_rules.yaml",
        "data/sdoh_social_cues.yaml",
        "data/sdoh_substance_cues.yaml",
        "data/section_headers.yaml",
        "data/status_vocab.yaml",
    ):
        transformed = transformed.replace(rname, f"{rname}.json")
    transformed = transformed.replace('resources.files("medscale.', 'resources.files("medscale_clinical.')
    transformed = transformed.replace("resources.files('medscale.", "resources.files('medscale_clinical.")
    transformed = transformed.replace('resources.files("medscale")', 'resources.files("medscale_clinical")')
    transformed = transformed.replace('find_spec("medscale.', 'find_spec("medscale_clinical.')
    transformed = transformed.replace(
        'Path(__file__).resolve().parents[2] / "models.jsonl"',
        'next((_p for _p in (Path(__file__).resolve().parents[2] / "models.jsonl", Path(__file__).resolve().parents[5] / "third_party" / "medscale-model-catalog-v3" / "models.jsonl") if _p.is_file()), Path(__file__).resolve().parents[2] / "models.jsonl")',
    )
    transformed = re.sub(
        r"^_MANIFEST_PII_LANGUAGES = manifest_pii_languages\(\)\s*$",
        "try:\n    _MANIFEST_PII_LANGUAGES = manifest_pii_languages()\nexcept Exception:\n    _MANIFEST_PII_LANGUAGES = set(DEFAULT_MODEL_PLACEHOLDER_LANGUAGES)\n",
        transformed,
        flags=re.MULTILINE,
    )
    transformed = re.sub(
        r"^_MANIFEST_ROWS = load_manifest_rows\(\)\s*$",
        "_MANIFEST_ROWS = load_manifest_rows() if MANIFEST_PATH.is_file() else []\n",
        transformed,
        flags=re.MULTILINE,
    )
    if rel_path == "openmed/clinical/status_vocab.py":
        transformed = transformed.replace(
            "def _parse_yaml_subset(text: str) -> dict[str, Any]:\n",
            "def _parse_yaml_subset(text: str) -> dict[str, Any]:\n    import json\n    if text.lstrip().startswith(\"{\"):\n        return json.loads(text)\n",
        )
    if rel_path == "openmed/processing/sentences.py":
        transformed = transformed.replace(
            "        try:\n"
            "            from pysbd import Segmenter  # type: ignore[import-not-found]\n"
            "        except ImportError as exc:  # pragma: no cover - depends on optional dependency\n"
            "            raise ImportError(\n"
            "                \"pySBD is required for sentence detection. \"\n"
            "                \"Install it with `pip install pysbd` or add the `pysbd` dependency.\"\n"
            "            ) from exc\n\n"
            "        segmenter = Segmenter(\n"
            "            language=language,\n"
            "            clean=clean,\n"
            "            char_span=True,\n"
            "        )",
            "        try:\n"
            "            from pysbd import Segmenter  # type: ignore[import-not-found]\n"
            "            segmenter = Segmenter(\n"
            "                language=language,\n"
            "                clean=clean,\n"
            "                char_span=True,\n"
            "            )\n"
            "        except ImportError:\n"
            "            import re as _re\n"
            "            from types import SimpleNamespace as _NS\n"
            "            class _StdlibSegmenter:\n"
            "                def segment(self, src: str):\n"
            "                    return [\n"
            "                        _NS(sent=m.group(0), start=m.start(), end=m.end())\n"
            "                        for m in _re.finditer(r\"[^\\n.!?]+(?:[.!?]+(?=\\s|$)|$)|\\n+\", src)\n"
            "                        if m.group(0).strip()\n"
            "                    ]\n"
            "            segmenter = _StdlibSegmenter()",
        )

    lines = transformed.splitlines(keepends=True)
    while lines and lines[0].lstrip().startswith("# SPDX-"):
        lines.pop(0)
    header_parts = [
        "# SPDX-License-Identifier: Apache-2.0\n",
        f"# Modified from maziyarpanahi/openmed@{PINNED_OPENMED_COMMIT[:8]} ({rel_path}): "
        "renamed package/symbols to medscale_clinical / MedScale.\n",
    ]
    if rel_path in MEDSPACY_TARGETS:
        header_parts.append(MEDSPACY_ATTRIBUTION_HEADER)
    return "".join(header_parts) + "".join(lines)


def _extract_package_lazy_map(mirror: pathlib.Path, rel_init: str, prefix: str) -> dict[str, tuple[str, str]]:
    """Build symbol -> (submodule, attr_name) map from upstream __init__.py."""
    path = mirror / rel_init
    src = path.read_text(encoding="utf-8")
    tree = ast.parse(src)
    mapping: dict[str, tuple[str, str]] = {}
    for node in tree.body:
        if isinstance(node, ast.Assign):
            for t in node.targets:
                if isinstance(t, ast.Name) and t.id == "_LAZY_IMPORTS" and isinstance(node.value, ast.Dict):
                    for k, v in zip(node.value.keys, node.value.values):
                        if isinstance(k, ast.Constant) and isinstance(v, ast.Constant) and isinstance(k.value, str) and isinstance(v.value, str):
                            mod = prefix + v.value
                            mapping[k.value] = (mod, k.value)
                elif isinstance(t, ast.Name) and t.id == "_CALIBRATION_EXPORTS" and isinstance(node.value, ast.Call):
                    for arg in node.value.args:
                        if isinstance(arg, ast.Set):
                            for elt in arg.elts:
                                if isinstance(elt, ast.Constant) and isinstance(elt.value, str):
                                    mapping[elt.value] = (f"{prefix}.calibration", elt.value)
        elif isinstance(node, ast.ImportFrom):
            mod = node.module or ""
            if node.level == 1 and not mod:
                for a in node.names:
                    if a.name != "*":
                        bound = a.asname or a.name
                        mapping[bound] = (f"{prefix}.{a.name}", "")
                continue
            full_mod = (prefix + ("." + mod if mod else "")) if node.level == 1 else mod.replace("openmed", "medscale_clinical")
            for a in node.names:
                if a.name != "*":
                    bound = a.asname or a.name
                    mapping[bound] = (full_mod, a.name)
    return mapping


LAZY_SUBPACKAGE_INITS: dict[str, str] = {
    "openmed/core/decoding/__init__.py": "medscale_clinical.core.decoding",
    "openmed/processing/__init__.py": "medscale_clinical.processing",
    "openmed/clinical/grounding/__init__.py": "medscale_clinical.clinical.grounding",
    "openmed/clinical/exporters/__init__.py": "medscale_clinical.clinical.exporters",
    "openmed/clinical/exporters/fhir/__init__.py": "medscale_clinical.clinical.exporters.fhir",
    "openmed/clinical/relations/__init__.py": "medscale_clinical.clinical.relations",
}


def _build_lazy_pkg_init(doc: str, version_line: str, lazy_map: dict[str, tuple[str, str]], preserve_block: str = "", include_all: bool = False) -> str:
    map_lines = [f'    {k!r}: ({v[0]!r}, {v[1]!r}),' for k, v in sorted(lazy_map.items())]
    all_block = f"__all__ = {sorted(lazy_map)!r}\n\n" if include_all else ""
    return (
        '# SPDX-License-Identifier: Apache-2.0\n'
        f'"""{doc}"""\n\n'
        'from __future__ import annotations\n\n'
        'import importlib as _importlib\n'
        'from typing import Any as _Any\n\n'
        f'{version_line}'
        f'{preserve_block}'
        f'{all_block}'
        '_LAZY_EXPORTS: dict[str, tuple[str, str]] = {\n'
        + "\n".join(map_lines)
        + '\n}\n\n'
        'def __getattr__(name: str) -> _Any:\n'
        '    if name in _LAZY_EXPORTS:\n'
        '        mod_name, attr = _LAZY_EXPORTS[name]\n'
        '        mod = _importlib.import_module(mod_name)\n'
        '        return mod if not attr else getattr(mod, attr)\n'
        '    try:\n'
        '        return _importlib.import_module(f"{__name__}.{name}")\n'
        '    except ImportError as exc:\n'
        '        raise AttributeError(f"module {__name__!r} has no attribute {name!r}") from exc\n'
    )


def verify_mirror(mirror: pathlib.Path) -> None:
    head = subprocess.check_output(["git", "-C", str(mirror), "rev-parse", "HEAD"], text=True).strip()
    if head != PINNED_OPENMED_COMMIT:
        raise SystemExit(f"Mirror HEAD {head} != pinned {PINNED_OPENMED_COMMIT}")


def sha256_file(p: pathlib.Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def ensure_init_packages(pkg_root: pathlib.Path, subfile: pathlib.Path) -> None:
    cur = subfile.parent
    while cur != pkg_root and pkg_root in cur.parents:
        init_f = cur / "__init__.py"
        if not init_f.exists():
            init_f.write_text('# SPDX-License-Identifier: Apache-2.0\n"""Vendored MedScale subpackage."""\n', encoding="utf-8")
        cur = cur.parent


def vendor_python(mirror: pathlib.Path, py_root: pathlib.Path) -> list[dict[str, str]]:
    try:
        import yaml as build_yaml
    except ImportError:
        build_yaml = None

    src_pkg = py_root / "src" / "medscale_clinical"
    preserve_contents = {}
    for rel in PRESERVE_EXISTING_REL:
        p = src_pkg / rel
        if p.is_file():
            preserve_contents[rel] = p.read_text(encoding="utf-8")

    # Remove stale generated files outside PRESERVE_EXISTING_REL (preserving clinical/__init__.py AST head)
    for old_f in list(src_pkg.rglob("*")):
        if old_f.is_file() and "__pycache__" not in old_f.parts:
            rel_old = old_f.relative_to(src_pkg).as_posix()
            if rel_old not in PRESERVE_EXISTING_REL:
                old_f.unlink()

    (src_pkg / "_yaml_compat.py").write_text(YAML_COMPAT_SOURCE, encoding="utf-8")
    (src_pkg / "_optional_deps.py").write_text(OPTIONAL_DEPS_SOURCE, encoding="utf-8")
    (src_pkg / "_quarantine.py").write_text(QUARANTINE_SOURCE, encoding="utf-8")
    (src_pkg / "worker_stdio.py").write_text(WORKER_STDIO_SOURCE, encoding="utf-8")

    alias_dir = py_root / "src" / "medscale"
    alias_dir.mkdir(parents=True, exist_ok=True)
    (alias_dir / "__init__.py").write_text(MEDSCALE_ALIAS_SOURCE, encoding="utf-8")

    records: list[dict[str, str]] = []
    pkg_root = mirror / "openmed"
    all_py = sorted(p for p in pkg_root.rglob("*.py") if "__pycache__" not in p.parts)

    root_map = _extract_package_lazy_map(mirror, "openmed/__init__.py", "medscale_clinical")
    core_map = _extract_package_lazy_map(mirror, "openmed/core/__init__.py", "medscale_clinical.core")
    clinical_map = _extract_package_lazy_map(mirror, "openmed/clinical/__init__.py", "medscale_clinical.clinical")

    for src_f in all_py:
        up_rel = src_f.relative_to(mirror).as_posix()
        inner_rel = up_rel.removeprefix("openmed/")
        dst_f = src_pkg / inner_rel
        dst_f.parent.mkdir(parents=True, exist_ok=True)
        ensure_init_packages(src_pkg, dst_f)

        if inner_rel in PRESERVE_EXISTING_REL:
            if inner_rel == "clinical/__init__.py":
                # Keep preserved clinical/__init__.py intact for test_package_exports.py AST check,
                # appending only PEP 562 lazy fallback outside tree-body ImportFrom/__all__.
                base_clin = preserve_contents[inner_rel].split("\n# --- PEP 562 lazy upstream exports ---")[0].rstrip()
                map_lines = [f'    {k!r}: ({v[0]!r}, {v[1]!r}),' for k, v in sorted(clinical_map.items())]
                suffix = (
                    "\n\n# --- PEP 562 lazy upstream exports ---\n"
                    "import importlib as _importlib\n"
                    "_CLINICAL_LAZY_EXPORTS: dict[str, tuple[str, str]] = {\n"
                    + "\n".join(map_lines)
                    + "\n}\n\n"
                    "def __getattr__(name: str):\n"
                    "    if name in _CLINICAL_LAZY_EXPORTS:\n"
                    "        mod_name, attr = _CLINICAL_LAZY_EXPORTS[name]\n"
                    "        return getattr(_importlib.import_module(mod_name), attr)\n"
                    "    try:\n"
                    '        return _importlib.import_module(f"{__name__}.{name}")\n'
                    "    except ImportError as exc:\n"
                    '        raise AttributeError(f"module {__name__!r} has no attribute {name!r}") from exc\n'
                )
                with dst_f.open("w", encoding="utf-8", newline="\r\n" if "\r\n" in preserve_contents[inner_rel] else "\n") as fh:
                    fh.write(base_clin + suffix)
            continue

        if up_rel == "openmed/__init__.py":
            (src_pkg / "_root_api.py").write_text(
                transform_python_source(src_f.read_text(encoding="utf-8"), up_rel),
                encoding="utf-8",
            )
            for fn_name in ("list_models", "get_model_max_length", "analyze_text"):
                root_map[fn_name] = ("medscale_clinical._root_api", fn_name)
            dst_f.write_text(
                _build_lazy_pkg_init(
                    "MedScale Python ecosystem interface (lazy stdlib-safe package root).",
                    '__version__ = "1.0.0"\n\n',
                    root_map,
                ),
                encoding="utf-8",
            )
        elif up_rel == "openmed/core/__init__.py":
            dst_f.write_text(
                _build_lazy_pkg_init(
                    "MedScale core utilities and lazy compatibility exports.",
                    "",
                    core_map,
                ),
                encoding="utf-8",
            )
        elif up_rel in LAZY_SUBPACKAGE_INITS:
            sub_prefix = LAZY_SUBPACKAGE_INITS[up_rel]
            sub_map = _extract_package_lazy_map(mirror, up_rel, sub_prefix)
            dst_f.write_text(
                _build_lazy_pkg_init(
                    "MedScale lazy compatibility subpackage.",
                    "",
                    sub_map,
                    include_all=True,
                ),
                encoding="utf-8",
            )
        elif up_rel == "openmed/interop/bridges/medcat.py":
            dst_f.write_text(MEDCAT_QUARANTINE_STUB, encoding="utf-8")
        elif up_rel == "openmed/interop/bridges/sdcmicro.py":
            dst_f.write_text(SDCMICRO_QUARANTINE_STUB, encoding="utf-8")
        else:
            raw = src_f.read_text(encoding="utf-8")
            dst_f.write_text(transform_python_source(raw, up_rel), encoding="utf-8")

        records.append(
            {
                "upstream": up_rel,
                "target": dst_f.relative_to(py_root).as_posix(),
                "sha256": sha256_file(dst_f),
            }
        )

    # Copy all permissive non-Python assets inside openmed/ (excluding binary font & b64 weights)
    for src_f in sorted(pkg_root.rglob("*")):
        if not src_f.is_file() or "__pycache__" in src_f.parts or src_f.suffix in {".py", ".pyc"}:
            continue
        up_rel = src_f.relative_to(mirror).as_posix()
        if up_rel in SKIP_DATA_FILES:
            continue
        dst_f = src_pkg / up_rel.removeprefix("openmed/")
        dst_f.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src_f, dst_f)
        if dst_f.suffix == ".yaml" and build_yaml is not None:
            parsed = build_yaml.safe_load(src_f.read_text(encoding="utf-8"))
            (dst_f.with_suffix(".yaml.json")).write_text(
                json.dumps(parsed, indent=2, sort_keys=True, ensure_ascii=False) + "\n",
                encoding="utf-8",
            )
        records.append(
            {
                "upstream": up_rel,
                "target": dst_f.relative_to(py_root).as_posix(),
                "sha256": sha256_file(dst_f),
            }
        )

    tp_dir = py_root / "third_party" / "openmed"
    tp_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(mirror / "LICENSE", tp_dir / "LICENSE")
    shutil.copy2(mirror / "NOTICE", tp_dir / "NOTICE")
    return records


def vendor_ts_sdk(mirror: pathlib.Path, ts_root: pathlib.Path) -> list[dict[str, str]]:
    up_ts = mirror / "clients" / "typescript"
    (ts_root / "src").mkdir(parents=True, exist_ok=True)
    (ts_root / "tests").mkdir(parents=True, exist_ok=True)

    pkg_json = {
        "name": "@medscale/sdk",
        "version": "1.0.0",
        "description": "Zero-dependency TypeScript client for MedScale local REST & workflow services (adapted from OpenMed v4.0.0 Apache-2.0 client).",
        "type": "module",
        "main": "./dist/index.js",
        "types": "./dist/index.d.ts",
        "exports": {".": {"types": "./dist/index.d.ts", "import": "./dist/index.js"}},
        "scripts": {"test": "node --test tests/sdk.test.mjs"},
        "license": "Apache-2.0",
        "files": ["dist", "README.md", "LICENSE", "NOTICE", "UPSTREAM.md"],
        "dependencies": {},
    }
    (ts_root / "package.json").write_text(json.dumps(pkg_json, indent=2) + "\n", encoding="utf-8")
    shutil.copy2(up_ts / "tsconfig.json", ts_root / "tsconfig.json")
    shutil.copy2(mirror / "LICENSE", ts_root / "LICENSE")
    shutil.copy2(mirror / "NOTICE", ts_root / "NOTICE")

    def rewrite_ts(txt: str, src_rel: str) -> str:
        header = (
            "// SPDX-License-Identifier: Apache-2.0\n"
            f"// Adapted from maziyarpanahi/openmed@{PINNED_OPENMED_COMMIT[:8]} ({src_rel}); "
            "renamed to @medscale/sdk / MedScale*.\n\n"
        )
        out = txt
        out = out.replace("OpenMedWorkflow", "MedScaleWorkflow")
        out = out.replace("OpenMedClient", "MedScaleClient")
        out = out.replace("OpenMedConfig", "MedScaleConfig")
        out = out.replace("OpenMedError", "MedScaleError")
        out = out.replace("OpenMed", "MedScale")
        out = out.replace("X-OpenMed-Key-Id", "X-MedScale-Key-Id")
        out = out.replace("openmed.agent.", "medscale.agent.")
        out = out.replace("openmed.", "medscale.")
        out = out.replace("openmed-", "medscale-")
        out = out.replace('"openmed"', '"medscale"')
        out = out.replace("'openmed'", "'medscale'")
        return header + out

    out_records = []
    for name in ("index.ts", "workflow-client.ts", "journey-workflows.generated.ts"):
        src = (up_ts / "src" / name).read_text(encoding="utf-8")
        dst = ts_root / "src" / name
        dst.write_text(rewrite_ts(src, f"clients/typescript/src/{name}"), encoding="utf-8")
        out_records.append(
            {
                "upstream": f"clients/typescript/src/{name}",
                "target": dst.as_posix(),
                "sha256": sha256_file(dst),
            }
        )

    (ts_root / "UPSTREAM.md").write_text(
        f"# Upstream provenance: @medscale/sdk\n\n"
        f"- Source repo: `https://github.com/maziyarpanahi/openmed`\n"
        f"- Pinned tag/commit: `v4.0.0` (`{PINNED_OPENMED_COMMIT}`)\n"
        f"- Original directory: `clients/typescript/`\n"
        f"- License: Apache-2.0 (see `LICENSE` and `NOTICE`)\n"
        f"- Modifications: Package and symbol names renamed to `@medscale/sdk`, `MedScaleClient`, `MedScaleWorkflowClient`, and `medscale.*` schema/header prefixes.\n",
        encoding="utf-8",
    )
    return out_records


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--mirror", default=r"D:\medscale-upstream-mirrors\openmed-v4.0.0")
    parser.add_argument("--repo", default=str(pathlib.Path(__file__).resolve().parents[1]))
    args = parser.parse_args(argv)

    mirror = pathlib.Path(args.mirror)
    repo = pathlib.Path(args.repo)
    verify_mirror(mirror)

    py_records = vendor_python(mirror, repo / "integrations" / "clinical-evidence-python")
    ts_records = vendor_ts_sdk(mirror, repo / "integrations" / "medscale-sdk-ts")

    print(f"Vendored {len(py_records)} Python/asset files into medscale_clinical + medscale alias")
    print(f"Vendored {len(ts_records)} TypeScript SDK files into @medscale/sdk")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
