#!/usr/bin/env python3
"""Audit tracked repository files, CLI help output, and RC packages for MedScale identity consistency.

Classifies any matches of inherited/superseded brand tokens (`openmed`, `open_med`,
`open-med`, `mesc`, `medorigin`, `everhealth`, `scalefold`) into:
  - allowed_provenance_and_legal
  - allowed_immutable_history
  - allowed_external_identifiers
  - unnecessary_inherited_branding (must be 0 under --strict)
"""
from __future__ import annotations

import argparse
from dataclasses import asdict, dataclass
import hashlib
from html.parser import HTMLParser
import importlib.util
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tarfile
import zipfile

EXPECTED_CATALOG_CANONICAL_SHA256 = (
    "4ff5eb3ad3d74f3132fa11f707e8f8b09110d80b675ff8185cca0b23b02bd648"
)

BRAND_PATTERN = re.compile(
    r"(?:openmed|(?<![a-z])open[_-]med(?![a-z])|medorigin|everhealth|scalefold|\bmesc(?:_[a-z0-9_]+)?\b)",
    re.IGNORECASE,
)

# Product-facing surfaces must never use comment/legacy/compat exemptions.
PRODUCT_UI_SURFACES = (
    "apps/desktop-tauri/src/",
    "apps/desktop-tauri/index.html",
    "apps/desktop-tauri/src-tauri/tauri.conf.json",
    "web/src/",
    "web/public/",
    "README.md",
    "README_ZH.md",
)

EXPLICIT_ATTRIBUTION_MARKERS = (
    "adapted from",
    "modified from",
    "derived from",
    "ported from",
    "maziyarpanahi/openmed",
    "openmed-labs/",
)

# Comment-only provenance markers (never matched against UI/string literals outside tests).
COMMENT_PROVENANCE_MARKERS = (
    "retrieved via openmed",
    "ported logic",
    "openmed_clinical",
    "openmed.",
    "openmed v3",
    "openmed v4",
    "openmed 3.0",
    "openmed's",
    "as in openmed",
    "as openmed",
    "by openmed",
    "of openmed",
    "like openmed",
    "like_openmed",
    "_openmed_",
    "the_openmed_",
    "in openmed",
    "every openmed",
    "openmed under",
    "openmed==",
    "port of openmed",
    "ported openmed",
    "(openmed",
    "openmed `",
    "openmed applies",
    "openmed validators",
    "openmed merger",
    "openmed pii entity merger",
    "openmed mlx",
    "openmed bert",
    "openmed falls back",
    "openmed computes",
    "openmed searches",
    "openmed names",
    "openmed defaults",
    "openmed default",
    "openmed splits",
    "openmed returns",
    "openmed model",
    "openmed python",
    "openmed family",
    "openmed docstring",
    "openmed zero-shot",
    "openmed reference",
    "openmed claim ledger",
    "github.com/maziyarpanahi",
    "openmed.life",
    "openmed/",
    "openmed@",
    "openmed-maintained",
    "maintained by openmed",
    "used by openmed",
    "openmed modification",
    "openmed curated",
    "openmed extension",
    "openmed chinese surname",
    "openmed clinical protection",
    "openmed-generated",
    "openmed-compatible",
    "openmed_compatible",
    "openmed head-to-head",
    "pinned openmed",
    "expected-runnable row without its own run; openmed",
    "reproduces",
    "medspacy",
)

# Strictly scoped external identifiers, HF model families, and backwards-compat aliases.
EXTERNAL_ID_LINE_PATTERNS = (
    re.compile(r"https://huggingface\.co/OpenMed"),
    re.compile(r"OpenMed/[A-Za-z0-9_.\-]*"),
    re.compile(r"openmed/[a-z0-9_.\-]+"),
    re.compile(r"OpenMed-(?:NER|PII|ZeroShot)-[A-Za-z0-9\-]+"),
    re.compile(r"openmed-pii-[a-z0-9\-]+"),
    re.compile(r"OpenMed-PII-\*"),
    re.compile(r"hf-openmed-[a-z0-9\-]+"),
    re.compile(r"OpenMed__(?:Synthetic[A-Za-z0-9\-]*|[A-Za-z0-9\-]+)"),
    re.compile(r"OpenMed_linked"),
    re.compile(r"openmed-ner-tiny"),
    re.compile(r"@misc\{panahi\d+openmed"),
    re.compile(r"title=\{OpenMed NER: Open-Source, Domain-Adapted State-of-the-Art"),
    re.compile(r"(?:\\?\"|')openmed_compatible(?:\\?\"|')"),
    re.compile(r"(?:\\?\"|')open_med_onnx(?:\\?\"|')"),
    re.compile(r"(?:\\?\"|')openmed_onnx(?:\\?\"|')"),
    re.compile(r"(?:\\?\"|')openmed_default(?:\\?\"|')"),
    re.compile(r"(?:\\?\"|')openmed-calendar-table(?:\\?\"|')"),
    re.compile(r"(?:\\?\"|')openmed_baseline(?:\\?\"|')"),
    re.compile(r"(?:\\?\"|')openmed/v4(?:\\?\"|')"),
    re.compile(r"\"python-worker\""),
    re.compile(r"openmed-python-"),
    re.compile(r"\"openmed_version\""),
    re.compile(r"071-openmed-evidence-center/CLAIM_LEDGER\.json"),
    re.compile(r'\["openmed",\s*"mesc",\s*"medorigin",\s*"everhealth"\]'),
    re.compile(r'(?:"|\\")OPENMED AHEAD(?:"|\\")'),
    re.compile(r"\bpub use external_artifact as mesc\b"),
    re.compile(r"\bMESC(?:_RELEASE[A-Z_]*|\s+(?:admit|verify))\b"),
    re.compile(r"https://github\.com/TheHalfMoon/MESC/"),
    re.compile(r"\"not a real MESC release\""),
    re.compile(r"mesc_artifact"),
    re.compile(r"\bmesc_admit_"),
)

UNIT_TEST_FN_EXTERNAL_REFS = (
    re.compile(r"\bfn\s+[a-z0-9_]*(?:like_openmed|reproduces_openmed|openmed_mlx_export|openmed_reference|openmed_repositories)[a-z0-9_]*\("),
)

SPEC_SEPARATION_TEST_PATTERNS = (
    re.compile(r"assert!?\("),
    re.compile(r"\.contains\("),
    re.compile(r'row\.label != "MESC"'),
    re.compile(r"\bseparate MESC project\b"),
    re.compile(r"\bMESC project separation\b"),
    re.compile(r"\bMESC absence\b"),
    re.compile(r"\bno MESC artifact\b"),
    re.compile(r"verdict:\s*\"OPENMED AHEAD\""),
    re.compile(r"what OpenMed still does better"),
    re.compile(r"See where OpenMed is ahead"),
)


def _is_legal_or_provenance_path(rel_posix: str) -> bool:
    name = PurePosixPath(rel_posix).name.upper()
    if name in {
        "LICENSE",
        "LICENSE.TXT",
        "LICENSE.MD",
        "NOTICE",
        "NOTICE.TXT",
        "NOTICE.MD",
        "UPSTREAM.MD",
        "THIRD_PARTY_NOTICES.MD",
    }:
        return True
    if any(
        rel_posix.startswith(prefix)
        for prefix in (
            "third_party/",
            "supply-chain/",
            "docs/identity/",
            "docs/legal/",
        )
    ):
        return True
    if "/third_party/" in rel_posix or rel_posix.endswith(
        ("/UPSTREAM.md", "/NOTICE", "/LICENSE")
    ):
        return True
    if rel_posix in {
        "apps/desktop-tauri/src/identity.test.ts",
        "scripts/audit_medscale_identity.py",
        "scripts/check_public_repository_hygiene.py",
        "scripts/tests/test_audit_medscale_identity.py",
        "integrations/clinical-evidence-python/README.md",
    }:
        return True
    return False


def _is_immutable_history_path(rel_posix: str) -> bool:
    if any(
        rel_posix.startswith(prefix)
        for prefix in (
            "specs/",
            "evidence/",
            "fixtures/",
            "docs/handoff/",
            "docs/beta/",
            "docs/security/",
            "docs/clinical/",
            "docs/privacy/",
            "scripts/evaluation/",
            "scripts/qualification/",
        )
    ):
        return True
    if rel_posix in {
        "scripts/run_comparative_benchmarks.py",
        "scripts/gen_mesc_036_fixtures.py",
        "scripts/tests/test_run_comparative_benchmarks.py",
    }:
        return True
    return False


def _is_product_ui_surface(rel_posix: str) -> bool:
    return any(rel_posix.startswith(p) or rel_posix == p for p in PRODUCT_UI_SURFACES)


def _is_comment_line(line: str) -> bool:
    stripped = line.lstrip()
    return stripped.startswith(("//", "#", "/*", "*"))


def _is_data_or_test_path(rel_posix: str) -> bool:
    return (
        "/tests/" in rel_posix
        or rel_posix.endswith(("_test.rs", "_tests.rs", ".test.ts", ".test.mjs", ".test.tsx"))
        or PurePosixPath(rel_posix).name.startswith("test_")
    )


def _is_external_identifier_context(rel_posix: str, text_line: str) -> bool:
    if rel_posix in {
        ".gitattributes",
        ".github/workflows/model-qualification.yml",
        ".github/workflows/model-qualification-batch.yml",
        ".github/workflows/perf-ab.yml",
    }:
        return True
    if rel_posix.startswith("crates/medscale-clinical/src/data/") and (
        _is_comment_line(text_line) or '"openmed-' in text_line or "OpenMed" in text_line
    ):
        return True
    for pat in EXTERNAL_ID_LINE_PATTERNS:
        if pat.search(text_line):
            return True
    if _is_data_or_test_path(rel_posix) and any(p.search(text_line) for p in SPEC_SEPARATION_TEST_PATTERNS):
        return True
    if rel_posix in {
        "crates/medscale-desktop/src/utility_surfaces.rs",
    } and any(p.search(text_line) for p in SPEC_SEPARATION_TEST_PATTERNS):
        return True
    if rel_posix in {
        "crates/medscale-contracts/src/doctor/mod.rs",
        "crates/medscale-contracts/src/external_artifact/mod.rs",
        "crates/medscale-contracts/src/fixture_ui/mod.rs",
        "crates/medscale-contracts/tests/external_artifact_import_compatibility.rs",
        "crates/medscale-core/src/doctor.rs",
        "crates/medscale-pack/src/external_artifact_verify.rs",
        "crates/medscale-pack/src/lib.rs",
        "crates/medscale-pack/Cargo.toml",
    } and "mesc" in text_line.lower():
        return True
    if rel_posix == "crates/medscale-core/src/authority/facade.rs" and "mesc_epochs" in text_line:
        return True
    if rel_posix.startswith("crates/medscale-core/tests/external_artifact_") and "mesc" in text_line.lower():
        return True
    if rel_posix.startswith("crates/") and any(p.search(text_line) for p in UNIT_TEST_FN_EXTERNAL_REFS):
        return True
    if rel_posix == "crates/medscale-pack/src/gliner_runtime.rs" and "OpenMed GLiNER span" in text_line:
        return True
    return False


def _is_package_script_legal_line(rel_posix: str, text_line: str) -> bool:
    if rel_posix not in {"scripts/package-tauri-preview.ps1", "scripts/package-tauri-release.ps1"}:
        return False
    lower = text_line.lower()
    return any(
        tok in lower
        for tok in (
            "third_party/",
            "maziyarpanahi/openmed",
            "licenses/openmed-v3.0.0",
            "licenses/medscale-model-catalog-v3",
            "bundles the openmed v3.0.0 model catalog",
        )
    )


def classify_line(rel_posix: str, line_no: int, line: str) -> AuditFinding | None:
    m = BRAND_PATTERN.search(line)
    if not m:
        return None
    lower_line = line.lower()

    if _is_legal_or_provenance_path(rel_posix) or _is_package_script_legal_line(rel_posix, line):
        category = "allowed_provenance_and_legal"
    elif _is_immutable_history_path(rel_posix):
        category = "allowed_immutable_history"
    elif _is_product_ui_surface(rel_posix):
        # Product UI and README allow only exact HuggingFace OpenMed/... model IDs (if any).
        if re.search(r"\"OpenMed/[A-Za-z0-9_.\-]+\"", line):
            category = "allowed_external_identifiers"
        else:
            category = "unnecessary_inherited_branding"
    elif any(marker in lower_line for marker in EXPLICIT_ATTRIBUTION_MARKERS) and (
        _is_comment_line(line) or "maziyarpanahi/openmed" in lower_line or "openmed-labs/" in lower_line
    ):
        category = "allowed_provenance_and_legal"
    elif _is_external_identifier_context(rel_posix, line):
        category = "allowed_external_identifiers"
    elif (_is_comment_line(line) or _is_data_or_test_path(rel_posix)) and any(
        marker in lower_line for marker in COMMENT_PROVENANCE_MARKERS
    ):
        category = "allowed_provenance_and_legal"
    elif rel_posix.startswith("integrations/") and _is_integrations_compat_line(rel_posix, line):
        category = "allowed_external_identifiers"
    else:
        category = "unnecessary_inherited_branding"

    return AuditFinding(
        category=category,
        path=rel_posix,
        line=line_no,
        match=m.group(0),
        snippet=line.strip()[:160],
    )


def _is_integrations_compat_line(rel_posix: str, line: str) -> bool:
    """Only allow explicit upstream fixtures, attribution, wire tokens, or compat symbol aliases inside integrations/."""
    lower = line.lower()
    if rel_posix == "integrations/clinical-evidence-python/pyproject.toml" and "third_party/openmed/" in lower:
        return True
    if rel_posix in {
        "integrations/medscale-kit-web/package.json",
        "integrations/medscale-sdk-ts/package.json",
    } and "adapted from openmed v4.0.0 apache-2.0" in lower:
        return True
    if rel_posix == "integrations/medscale-kit-web/tests/kit_web.test.mjs" and "huggingface openmed lookup" in lower:
        return True
    if "integrations/clinical-evidence-python/tests/upstream_reference/" in rel_posix:
        return True
    if rel_posix.startswith("integrations/medscale-cross-platform/"):
        if (
            "/tests/fixtures/" in rel_posix
            or "/tests/mobile/" in rel_posix
            or "/scripts/parity/" in rel_posix
            or (_is_comment_line(line) and "openmed" in lower)
        ):
            return True
    if not rel_posix.startswith("integrations/clinical-evidence-python/"):
        return False
    if _is_data_or_test_path(rel_posix):
        return True
    if rel_posix.startswith(
        (
            "integrations/clinical-evidence-python/src/medscale_clinical/clinical/data/",
            "integrations/clinical-evidence-python/src/medscale_clinical/clinical/exporters/fhir/definitions/",
            "integrations/clinical-evidence-python/src/medscale_clinical/clinical/grounding/data/",
            "integrations/clinical-evidence-python/src/medscale_clinical/clinical/relations/data/",
            "integrations/clinical-evidence-python/src/medscale_clinical/core/data/",
            "integrations/clinical-evidence-python/src/medscale_clinical/core/decoding/OFFSET_CONTRACT.md",
            "integrations/clinical-evidence-python/src/medscale_clinical/eval/",
            "integrations/clinical-evidence-python/src/medscale_clinical/mcp/fixtures/",
            "integrations/clinical-evidence-python/src/medscale_clinical/processing/resources/segmenter/",
            "integrations/clinical-evidence-python/src/medscale_clinical/training/",
        )
    ) and any(
        tok in lower
        for tok in (
            "openmed/",
            "openmed.",
            "openmed-",
            "@openmed-",
            "openmed-maintained",
            "openmed-authored",
            "openmed dedicates",
            "openmed synthetic",
            "maintained by openmed",
            "openmed curated",
            "openmed extension",
            "openmed chinese surname",
            "openmed clinical protection",
            "used by openmed",
            "openmed modification",
            "openmed-generated",
            "openmed's",
            "openmed exchanges entity spans",
            "openmedmlxtests.swift",
            "com/openmed/",
            "_openmed_fhir_extension_base_url",
            "openmed_runner",
            "openmed://",
            "openmed-indic-alias",
            '"openmed',
        )
    ):
        return True
    if rel_posix.endswith("attestation.schema.json") and '"OPENMED_OFFLINE"' in line:
        return True
    if rel_posix.endswith(".schema.json") and any(tok in lower for tok in ('"openmed"', "openmed.", "openmed-")):
        return True
    # Explicitly scope code-level backwards-compatibility aliases, wire names, and internal sentinels;
    # reject arbitrary product-facing English prose or HTML headings like <h1>OpenMed ...</h1>.
    if re.search(r"<(?:title|h[1-6])>", lower) or "pip install openmed" in lower:
        return False
    compat_patterns = (
        r"\b_?openmed_[a-z0-9_]+\b",
        r"\b[a-z0-9_]+_openmed(?:_[a-z0-9_]+)?\b",
        r"\b_?OPENMED_(?!OFFLINE\b)[A-Z0-9_{}]+\b",
        r"OPENMED\[_-\]PHI",
        r"__OPENMED_INTERNAL_QI__:",
        r"\"prompt_name\":\s*\"openmed-clinical-workflow\"",
        r"\bOpenMed[A-Z][A-Za-z0-9_]+\b",
        r"\bDecisionRequestShape\.OPENMED\b",
        r"\bOPENMED\s*=\s*\"medscale_clinical\"",
        r"\"name\":\s*\"openmed_[a-z0-9_]+\"",
        r"Patient/openmed-subject",
        r"org\.openmed\.execution",
        r"openmed://",
        r"openmed\.[a-z0-9_.\-]+",
        r"openmed-(?:provenance|auditevent|surrogate-vault|policy-migration|ack|population-risk|local-date-shift|redacted|response|\{|5a7751)",
        r'class="openmed-[a-z0-9\-]+',
        r"@openmed\.invalid",
        r"/OpenMedSafeText",
        r"openmed-mlx\.json",
        r"\"[^\"]*OPENMED_\{",
        r"\"?\^/openmed/",
        r"\bmust be an openmed module\b",
        r'_one\("OPENMED(?:-SYN)?"\)',
        r'\("OPENMED",\s*"2\.16\.840',
        r'"OPENMED",\s*"MR"',
    )
    return any(re.search(pat, line) for pat in compat_patterns)


@dataclass(frozen=True)
class AuditFinding:
    category: str
    path: str
    line: int
    match: str
    snippet: str


def scan_repository(repo_root: Path) -> dict[str, list[AuditFinding]]:
    results: dict[str, list[AuditFinding]] = {
        "allowed_provenance_and_legal": [],
        "allowed_immutable_history": [],
        "allowed_external_identifiers": [],
        "unnecessary_inherited_branding": [],
    }
    raw_files = subprocess.check_output(
        ["git", "ls-files", "-z"],
        cwd=repo_root,
    ).decode("utf-8", errors="replace").split("\0")

    for rel in raw_files:
        if not rel:
            continue
        rel_posix = rel.replace("\\", "/")
        # Flag unnecessary donor branding in directory segments OR filenames.
        if BRAND_PATTERN.search(rel_posix):
            if _is_legal_or_provenance_path(rel_posix):
                results["allowed_provenance_and_legal"].append(
                    AuditFinding("allowed_provenance_and_legal", rel_posix, 0, "PATH", rel_posix)
                )
            elif _is_immutable_history_path(rel_posix):
                results["allowed_immutable_history"].append(
                    AuditFinding("allowed_immutable_history", rel_posix, 0, "PATH", rel_posix)
                )
            elif rel_posix.startswith("integrations/clinical-evidence-python/src/medscale_clinical/tests"):
                results["allowed_external_identifiers"].append(
                    AuditFinding("allowed_external_identifiers", rel_posix, 0, "PATH", rel_posix)
                )
            else:
                results["unnecessary_inherited_branding"].append(
                    AuditFinding("unnecessary_inherited_branding", rel_posix, 0, "PATH", rel_posix)
                )

        path = repo_root / rel
        if not path.is_file():
            continue
        data = path.read_bytes()
        if b"\x00" in data[:4096]:
            continue
        text = data.decode("utf-8", errors="replace")
        for idx, line in enumerate(text.splitlines(), 1):
            finding = classify_line(rel_posix, idx, line)
            if finding is not None:
                results[finding.category].append(finding)
    results["unnecessary_inherited_branding"].extend(
        audit_catalog_semantic_identity(repo_root)
    )
    return results


def _load_catalog_identity_module(repo_root: Path | None = None):
    candidates = []
    if repo_root is not None:
        candidates.append(repo_root)
    candidates.append(Path(__file__).resolve().parents[1])
    mod_path = None
    for base in candidates:
        p = (
            base
            / "integrations"
            / "clinical-evidence-python"
            / "src"
            / "medscale_clinical"
            / "core"
            / "catalog_identity.py"
        )
        if p.is_file():
            mod_path = p
            break
    if mod_path is None:
        return None
    spec = importlib.util.spec_from_file_location("_medscale_audit_catalog_identity", mod_path)
    if spec is None or spec.loader is None:
        return None
    mod = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = mod
    spec.loader.exec_module(mod)
    return mod


def audit_catalog_semantic_identity(repo_root: Path) -> list[AuditFinding]:
    findings: list[AuditFinding] = []
    manifest_rel = "third_party/medscale-model-catalog-v3/models.jsonl"
    manifest_path = repo_root / manifest_rel
    identity_mod = _load_catalog_identity_module(repo_root)
    if manifest_path.is_file() and identity_mod is not None:
        seen_aliases: set[str] = set()
        seen_names: set[str] = set()
        canonical_lines: list[str] = []
        row_count = 0
        for idx, raw in enumerate(
            manifest_path.read_text(encoding="utf-8").splitlines(), 1
        ):
            if not raw.strip():
                continue
            row_count += 1
            try:
                row = json.loads(raw)
            except json.JSONDecodeError as exc:
                findings.append(
                    AuditFinding("unnecessary_inherited_branding", manifest_rel, idx, "JSON", str(exc))
                )
                continue
            repo_id = row.get("repo_id")
            if not isinstance(repo_id, str) or not repo_id.strip():
                findings.append(
                    AuditFinding("unnecessary_inherited_branding", manifest_rel, idx, "MISSING_REPO_ID", "empty source_repo_id")
                )
                continue
            ident = identity_mod.derive_medscale_catalog_identity(repo_id)
            pub_lower = ident.source_publisher.lower()
            if not ident.medscale_catalog_id.startswith("medscale/"):
                findings.append(
                    AuditFinding("unnecessary_inherited_branding", manifest_rel, idx, "ALIAS", ident.medscale_catalog_id)
                )
            if not ident.display_name.startswith("MedScale "):
                findings.append(
                    AuditFinding("unnecessary_inherited_branding", manifest_rel, idx, "DISPLAY_NAME", ident.display_name)
                )
            if pub_lower in re.split(r"[^a-z0-9]+", ident.medscale_catalog_id.lower()) or pub_lower in re.split(r"[^a-z0-9]+", ident.display_name.lower()):
                findings.append(
                    AuditFinding("unnecessary_inherited_branding", manifest_rel, idx, "PUBLISHER_LEAK", f"{ident.medscale_catalog_id} | {ident.display_name}")
                )
            if BRAND_PATTERN.search(ident.medscale_catalog_id) or BRAND_PATTERN.search(ident.display_name):
                findings.append(
                    AuditFinding("unnecessary_inherited_branding", manifest_rel, idx, "BRAND_IN_ALIAS", f"{ident.medscale_catalog_id} | {ident.display_name}")
                )
            if ident.medscale_catalog_id in seen_aliases or ident.display_name in seen_names:
                findings.append(
                    AuditFinding("unnecessary_inherited_branding", manifest_rel, idx, "COLLISION", f"{ident.medscale_catalog_id} | {ident.display_name}")
                )
            seen_aliases.add(ident.medscale_catalog_id)
            seen_names.add(ident.display_name)
            canonical_lines.append(
                f"{ident.source_repo_id}\t{ident.medscale_catalog_id}\t{ident.display_name}\n"
            )
        if row_count != 2266:
            findings.append(
                AuditFinding("unnecessary_inherited_branding", manifest_rel, 0, "ROW_COUNT", f"expected 2266 got {row_count}")
            )
        digest = hashlib.sha256("".join(canonical_lines).encode("utf-8")).hexdigest()
        if digest != EXPECTED_CATALOG_CANONICAL_SHA256:
            findings.append(
                AuditFinding("unnecessary_inherited_branding", manifest_rel, 0, "CANONICAL_SHA256", f"{digest} != {EXPECTED_CATALOG_CANONICAL_SHA256}")
            )

    summary_rel = "web/src/generated/models-summary.json"
    summary_path = repo_root / summary_rel
    if (repo_root / "web/src/lib/model-identity.ts").is_file() and summary_path.is_file():
        try:
            summary = json.loads(summary_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            findings.append(
                AuditFinding("unnecessary_inherited_branding", summary_rel, 0, "JSON", str(exc))
            )
        else:
            for idx, item in enumerate(summary.get("featured", []), 1):
                cid = str(item.get("medscale_catalog_id") or "")
                dn = str(item.get("display_name") or "")
                src = str(item.get("source_repo_id") or "")
                if not cid.startswith("medscale/") or BRAND_PATTERN.search(cid):
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", summary_rel, idx, "FEATURED_ALIAS", cid)
                    )
                if not dn.startswith("MedScale ") or BRAND_PATTERN.search(dn):
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", summary_rel, idx, "FEATURED_NAME", dn)
                    )
                if not src:
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", summary_rel, idx, "FEATURED_SOURCE", "missing source_repo_id")
                    )
    return findings


def audit_cli_binary(cli_bin: Path) -> list[AuditFinding]:
    findings: list[AuditFinding] = []
    commands = [
        [],
        ["status", "--help"],
        ["capabilities", "--help"],
        ["doctor", "--help"],
        ["vault", "--help"],
        ["patient", "--help"],
        ["privacy", "--help"],
        ["clinical", "--help"],
        ["units", "--help"],
        ["multimodal", "--help"],
        ["dicom", "--help"],
        ["interop", "--help"],
        ["eval", "--help"],
        ["batch", "--help"],
        ["mcp", "--help"],
        ["serve", "--help"],
        ["skills", "--help"],
        ["worker", "--help"],
        ["packs", "--help"],
        ["med-agent", "--help"],
        ["data-source", "--help"],
        ["snapshot", "--help"],
        ["data-view", "--help"],
        ["knowledge", "--help"],
        ["research", "--help"],
        ["project", "--help"],
    ]
    for sub in commands:
        args = [str(cli_bin), *(sub if sub else ["--help"])]
        proc = subprocess.run(args, capture_output=True, text=True, check=False, timeout=15)
        combined = proc.stdout + "\n" + proc.stderr
        cmd_label = "medscale " + (" ".join(sub) if sub else "--help")
        for idx, line in enumerate(combined.splitlines(), 1):
            m = BRAND_PATTERN.search(line)
            if not m:
                continue
            if re.search(r"\"?OpenMed/[A-Za-z0-9_.\-]+\"?", line) or re.search(
                r"\[aliases:\s*[^\]]*python-worker", line, re.IGNORECASE
            ):
                continue
            findings.append(
                AuditFinding(
                    "unnecessary_inherited_branding",
                    f"cli:{cmd_label}",
                    idx,
                    m.group(0),
                    line.strip()[:160],
                )
            )
    return findings


RC_SCANNABLE_EXTS = {".md", ".txt", ".json", ".sums", ".xml", ".toml", ".yml", ".yaml"}
WEB_SCANNABLE_EXTS = {".html", ".txt", ".json", ".xml", ".svg", ".js", ".css", ".webmanifest"}


def _is_allowed_rc_member_path(rel: str) -> bool:
    lower = rel.lower()
    name = PurePosixPath(rel).name.lower()
    return "third_party" in lower or "licenses/" in lower or "license" in name or "notice" in name


def _is_verbatim_upstream_notice_member(rel: str) -> bool:
    norm = rel.replace("\\", "/").lstrip("./").lower()
    return (
        norm.startswith("licenses/medscale-model-catalog-v3/")
        or "third_party/medscale-model-catalog-v3/" in norm
    )


def _scan_rc_text(label: str, text: str, *, legal_notice_member: bool = False, member_path: str = "") -> list[AuditFinding]:
    findings: list[AuditFinding] = []
    verbatim_notice = _is_verbatim_upstream_notice_member(member_path) if member_path else False
    for idx, line in enumerate(text.splitlines(), 1):
        m = BRAND_PATTERN.search(line)
        if not m:
            continue
        lower = line.lower()
        if (
            (verbatim_notice and "openmed" in lower and not any(b in lower for b in ("everhealth", "scalefold", "medorigin")))
            or re.search(r"\"?OpenMed/[A-Za-z0-9_.\-]+\"?", line)
            or "https://huggingface.co/openmed" in lower
            or "third_party/" in lower
            or "licenses/medscale-model-catalog-v3" in lower
            or "bundles the openmed v3.0.0 model catalog" in lower
            or (
                "maziyarpanahi/openmed" in lower
                and ("apache-2.0" in lower or "license" in lower or "notice" in lower or "upstream" in lower or "adapted" in lower)
            )
            or (legal_notice_member and ("openmed" in lower and ("apache" in lower or "copyright" in lower or "upstream" in lower or "notice" in lower or "license" in lower or "model" in lower)))
        ):
            continue
        findings.append(
            AuditFinding("unnecessary_inherited_branding", label, idx, m.group(0), line.strip()[:160])
        )
    return findings


def _scan_rc_archive(rel: str, archive_path: Path) -> list[AuditFinding]:
    findings: list[AuditFinding] = []
    suffixes = "".join(archive_path.suffixes).lower()
    if suffixes.endswith(".zip"):
        with zipfile.ZipFile(archive_path) as zf:
            for info in zf.infolist():
                member = info.filename.replace("\\", "/")
                if BRAND_PATTERN.search(member) and not _is_allowed_rc_member_path(member):
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", f"rc:{rel}!{member}", 0, "PATH", member)
                    )
                if info.is_dir():
                    continue
                mpath = PurePosixPath(member)
                if mpath.suffix.lower() in RC_SCANNABLE_EXTS or mpath.name.upper() in {"NOTICE", "LICENSE", "README"}:
                    if info.file_size > 8 * 1024 * 1024:
                        continue
                    data = zf.read(info.filename)
                    if b"\x00" in data[:4096]:
                        continue
                    findings.extend(
                        _scan_rc_text(
                            f"rc:{rel}!{member}",
                            data.decode("utf-8", errors="replace"),
                            legal_notice_member=_is_allowed_rc_member_path(member) or "notices.zip" in rel.lower(),
                            member_path=member,
                        )
                    )
    elif suffixes.endswith(".tar.gz") or suffixes.endswith(".tgz"):
        with tarfile.open(archive_path, "r:gz") as tf:
            for info in tf.getmembers():
                member = info.name.replace("\\", "/")
                if BRAND_PATTERN.search(member) and not _is_allowed_rc_member_path(member):
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", f"rc:{rel}!{member}", 0, "PATH", member)
                    )
                if not info.isfile():
                    continue
                mpath = PurePosixPath(member)
                if mpath.suffix.lower() in RC_SCANNABLE_EXTS or mpath.name.upper() in {"NOTICE", "LICENSE", "README"}:
                    if info.size > 8 * 1024 * 1024:
                        continue
                    extracted = tf.extractfile(info)
                    if extracted is None:
                        continue
                    data = extracted.read()
                    if b"\x00" in data[:4096]:
                        continue
                    findings.extend(
                        _scan_rc_text(
                            f"rc:{rel}!{member}",
                            data.decode("utf-8", errors="replace"),
                            legal_notice_member=_is_allowed_rc_member_path(member),
                            member_path=member,
                        )
                    )
    return findings


def audit_rc_directory(rc_dir: Path) -> list[AuditFinding]:
    findings: list[AuditFinding] = []
    if not rc_dir.exists():
        findings.append(
            AuditFinding("unnecessary_inherited_branding", str(rc_dir), 0, "MISSING", "RC directory does not exist")
        )
        return findings
    for p in sorted(rc_dir.rglob("*")):
        rel = p.relative_to(rc_dir).as_posix()
        if BRAND_PATTERN.search(rel):
            if _is_allowed_rc_member_path(rel):
                pass
            else:
                findings.append(
                    AuditFinding("unnecessary_inherited_branding", f"rc:{rel}", 0, "PATH", rel)
                )
        if not p.is_file():
            continue
        if rel.startswith("files/") and not (
            p.name.startswith("MedScale_") or p.name.startswith("medscale-") or p.name == "SHA256SUMS"
        ):
            findings.append(
                AuditFinding("unnecessary_inherited_branding", f"rc:{rel}", 0, "FILENAME", p.name)
            )
        suffixes = "".join(p.suffixes).lower()
        if p.suffix.lower() in RC_SCANNABLE_EXTS or p.name in {"SHA256SUMS", "RELEASE_NOTES.md", "NOTICE.md"}:
            findings.extend(
                _scan_rc_text(
                    f"rc:{rel}",
                    p.read_text(encoding="utf-8", errors="replace"),
                    legal_notice_member=_is_allowed_rc_member_path(rel),
                )
            )
        elif suffixes.endswith(".zip") or suffixes.endswith(".tar.gz") or suffixes.endswith(".tgz"):
            findings.extend(_scan_rc_archive(rel, p))
    return findings


def audit_web_export_directory(web_out_dir: Path) -> list[AuditFinding]:
    findings: list[AuditFinding] = []
    if not web_out_dir.is_dir():
        findings.append(
            AuditFinding("unnecessary_inherited_branding", str(web_out_dir), 0, "MISSING", "Web export directory does not exist")
        )
        return findings
    for p in sorted(web_out_dir.rglob("*")):
        rel = p.relative_to(web_out_dir).as_posix()
        if BRAND_PATTERN.search(rel):
            findings.append(
                AuditFinding("unnecessary_inherited_branding", f"web_out:{rel}", 0, "PATH", rel)
            )
        if not p.is_file() or p.suffix.lower() not in WEB_SCANNABLE_EXTS:
            continue
        text = p.read_text(encoding="utf-8", errors="replace")
        for idx, line in enumerate(text.splitlines(), 1):
            for m in BRAND_PATTERN.finditer(line):
                start = max(0, m.start() - 60)
                end = min(len(line), m.end() + 80)
                window = line[start:end]
                wlower = window.lower()
                if (
                    re.search(r"OpenMed/[A-Za-z0-9_.\-]+", window)
                    or "https://huggingface.co/openmed" in wlower
                    or "maziyarpanahi/openmed" in wlower
                    or "bundles the openmed" in wlower
                    or "openmed catalog" in wlower
                    or "openmed model" in wlower
                ):
                    continue
                findings.append(
                    AuditFinding(
                        "unnecessary_inherited_branding",
                        f"web_out:{rel}",
                        idx,
                        m.group(0),
                        window.strip()[:160],
                    )
                )
    findings.extend(_audit_web_semantic_catalog(web_out_dir))
    return findings


class _CatalogHtmlInspector(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self._in_th = False
        self._th_buf: list[str] = []
        self._title_depth = 0
        self._title_buf: list[str] = []
        self.headers: list[str] = []
        self.model_titles: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        t = tag.lower()
        if t == "th":
            self._in_th = True
            self._th_buf = []
        attr_map = dict(attrs)
        if self._title_depth > 0:
            self._title_depth += 1
        elif attr_map.get("data-model-title") == "true":
            self._title_depth = 1
            self._title_buf = []

    def handle_data(self, data: str) -> None:
        if self._in_th:
            self._th_buf.append(data)
        if self._title_depth > 0:
            self._title_buf.append(data)

    def handle_endtag(self, tag: str) -> None:
        if tag.lower() == "th" and self._in_th:
            self._in_th = False
            self.headers.append("".join(self._th_buf).strip())
        if self._title_depth > 0:
            self._title_depth -= 1
            if self._title_depth == 0:
                self.model_titles.append(" ".join("".join(self._title_buf).split()))


def _audit_web_semantic_catalog(web_out_dir: Path) -> list[AuditFinding]:
    findings: list[AuditFinding] = []
    stale_headers = {"source repository", "معرّف النموذج المصدري"}
    for rel_html in ("models/index.html", "ar/models/index.html"):
        html_path = web_out_dir / rel_html
        if not html_path.is_file():
            continue
        html = html_path.read_text(encoding="utf-8", errors="replace")
        parser = _CatalogHtmlInspector()
        parser.feed(html)
        parser.close()
        for hdr in parser.headers:
            if hdr.casefold() in stale_headers:
                findings.append(
                    AuditFinding(
                        "unnecessary_inherited_branding",
                        f"web_out:{rel_html}",
                        0,
                        "STALE_COLUMN_HEADER",
                        f"Forbidden table header: {hdr}",
                    )
                )
        if not parser.model_titles:
            findings.append(
                AuditFinding(
                    "unnecessary_inherited_branding",
                    f"web_out:{rel_html}",
                    0,
                    "MISSING_MODEL_TITLES",
                    "Rendered models page must expose data-model-title elements",
                )
            )
        for clean in parser.model_titles:
            if BRAND_PATTERN.search(clean) or not clean.startswith("MedScale "):
                findings.append(
                    AuditFinding(
                        "unnecessary_inherited_branding",
                        f"web_out:{rel_html}",
                        0,
                        "MODEL_TITLE_BRAND",
                        clean[:160],
                    )
                )

    index_path = web_out_dir / "data" / "models-index.json"
    if index_path.is_file():
        try:
            payload = json.loads(index_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            findings.append(
                AuditFinding("unnecessary_inherited_branding", "web_out:data/models-index.json", 0, "JSON", str(exc))
            )
        else:
            rows = payload.get("rows", []) if isinstance(payload, dict) else []
            if len(rows) != 2266:
                findings.append(
                    AuditFinding(
                        "unnecessary_inherited_branding",
                        "web_out:data/models-index.json",
                        0,
                        "ROW_COUNT",
                        f"expected 2266 got {len(rows)}",
                    )
                )
            identity_mod = _load_catalog_identity_module()
            seen_repos: set[str] = set()
            seen_ids: set[str] = set()
            seen_dns: set[str] = set()
            for idx, entry in enumerate(rows, 1):
                if isinstance(entry, list) and entry and isinstance(entry[0], str):
                    src = entry[0]
                    cid = entry[1] if len(entry) > 1 and isinstance(entry[1], str) else ""
                    dn = entry[2] if len(entry) > 2 and isinstance(entry[2], str) else ""
                elif isinstance(entry, dict):
                    src = str(entry.get("source_repo_id") or entry.get("repo_id") or "")
                    cid = str(entry.get("id") or entry.get("medscale_catalog_id") or "")
                    dn = str(entry.get("dn") or entry.get("display_name") or "")
                else:
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", "web_out:data/models-index.json", idx, "ROW_SHAPE", repr(entry)[:120])
                    )
                    continue
                if not src or src in seen_repos:
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", "web_out:data/models-index.json", idx, "INDEX_SOURCE", src[:120])
                    )
                seen_repos.add(src)
                if identity_mod is not None:
                    derived = identity_mod.derive_medscale_catalog_identity(src)
                    cid = cid or derived.medscale_catalog_id
                    dn = dn or derived.display_name
                if cid and (not cid.startswith("medscale/") or BRAND_PATTERN.search(cid) or cid in seen_ids):
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", "web_out:data/models-index.json", idx, "INDEX_ID", cid[:120])
                    )
                if dn and (not dn.startswith("MedScale ") or BRAND_PATTERN.search(dn) or dn in seen_dns):
                    findings.append(
                        AuditFinding("unnecessary_inherited_branding", "web_out:data/models-index.json", idx, "INDEX_NAME", dn[:120])
                    )
                if cid:
                    seen_ids.add(cid)
                if dn:
                    seen_dns.add(dn)
    return findings


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Audit MedScale product identity alignment.")
    parser.add_argument("--repo-root", type=Path, default=Path("."))
    parser.add_argument("--cli-bin", type=Path, default=None)
    parser.add_argument("--rc-dir", type=Path, default=None)
    parser.add_argument("--web-out-dir", type=Path, default=None)
    parser.add_argument("--strict", action="store_true", help="Exit non-zero if any unnecessary inherited branding exists.")
    parser.add_argument("--json", action="store_true", help="Emit structured JSON report.")
    args = parser.parse_args(argv)

    repo_root = args.repo_root.resolve()
    grouped = scan_repository(repo_root)
    if args.cli_bin is not None:
        grouped["unnecessary_inherited_branding"].extend(audit_cli_binary(args.cli_bin))
    if args.rc_dir is not None:
        grouped["unnecessary_inherited_branding"].extend(audit_rc_directory(args.rc_dir))
    if args.web_out_dir is not None:
        grouped["unnecessary_inherited_branding"].extend(audit_web_export_directory(args.web_out_dir))

    counts = {k: len(v) for k, v in grouped.items()}
    if args.json:
        print(
            json.dumps(
                {
                    "counts": counts,
                    "unnecessary_inherited_branding": [
                        asdict(item) for item in grouped["unnecessary_inherited_branding"]
                    ],
                },
                indent=2,
            )
        )
    else:
        print("MedScale Identity Audit Summary:")
        for k, c in counts.items():
            print(f"  {k}: {c}")
        if grouped["unnecessary_inherited_branding"]:
            print("Unnecessary inherited branding hits:")
            for item in grouped["unnecessary_inherited_branding"][:50]:
                print(f"  - {item.path}:{item.line} [{item.match}] {item.snippet}")

    if args.strict and counts["unnecessary_inherited_branding"] > 0:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
