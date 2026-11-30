#!/usr/bin/env python3
"""Verify MedScale catalog, compatibility registry, and execution receipts.

Validates offline without network access that:
- third_party/medscale-model-catalog-v3/models.jsonl matches source.json SHA-256
  and contains 2,266 unique catalog entries;
- crates/medscale-pack/src/compatibility.rs declares 1,473 unique EXECUTED_MODELS
  and 262 MEASURED_OVER_BOUND entries, all present in models.jsonl with 40-hex
  lowercase revisions;
- evidence/103-local-model-catalog/wave_g_multifamily_execution_receipts.json
  accurately deduplicates 1,473 unique catalog models + 4 unique external
  multi-family models = 1,477 unique executed models across 1,482 total
  receipts (5 flagged as supplemental re-runs already in EXECUTED_MODELS),
  with zero retained weights and zero clinically validated models.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from scripts.verify_medscale_catalog_bundle import verify_bundle  # noqa: E402

HEX40_LOWER = re.compile(r"^[0-9a-f]{40}$")
SHA256_LOWER = re.compile(r"^[0-9a-f]{64}$")

EXECUTED_BLOCK_RE = re.compile(
    r"pub\s+const\s+EXECUTED_MODELS:\s*&\[ExecutedModel\]\s*=\s*&\[(.*?)\];",
    re.DOTALL,
)
EXECUTED_ENTRY_RE = re.compile(
    r'ExecutedModel\s*\{\s*'
    r'repo_id:\s*"([^"]+)",\s*'
    r'revision:\s*"([^"]+)",\s*'
    r'runtime:\s*"([^"]+)",\s*'
    r'weight_file:\s*"([^"]+)",\s*'
    r'evidence_run:\s*"([^"]+)",?\s*'
    r'\}',
    re.DOTALL,
)
OVER_BOUND_BLOCK_RE = re.compile(
    r"pub\s+const\s+MEASURED_OVER_BOUND:\s*&\[\(&str,\s*&str,\s*u64\)\]\s*=\s*&\[(.*?)\];",
    re.DOTALL,
)
OVER_BOUND_ENTRY_RE = re.compile(
    r'\(\s*"([^"]+)",\s*"([^"]+)",\s*([0-9_]+),?\s*\)',
    re.DOTALL,
)


def parse_catalog_repos(models_jsonl: Path) -> list[str]:
    repos: list[str] = []
    seen: set[str] = set()
    for idx, line in enumerate(models_jsonl.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip():
            raise ValueError(f"empty line at {models_jsonl}:{idx}")
        row = json.loads(line)
        repo_id = row.get("repo_id")
        if not isinstance(repo_id, str) or not repo_id.strip():
            raise ValueError(f"missing repo_id at {models_jsonl}:{idx}")
        if repo_id in seen:
            raise ValueError(f"duplicate catalog repo_id {repo_id!r}")
        seen.add(repo_id)
        repos.append(repo_id)
    return repos


def parse_compatibility_rs(compat_path: Path) -> tuple[list[dict[str, str]], list[tuple[str, str, int]]]:
    text = compat_path.read_text(encoding="utf-8")
    exec_match = EXECUTED_BLOCK_RE.search(text)
    if not exec_match:
        raise ValueError("EXECUTED_MODELS constant not found in compatibility.rs")
    executed = [
        {
            "repo_id": m.group(1),
            "revision": m.group(2),
            "runtime": m.group(3),
            "weight_file": m.group(4),
            "evidence_run": m.group(5),
        }
        for m in EXECUTED_ENTRY_RE.finditer(exec_match.group(1))
    ]

    over_match = OVER_BOUND_BLOCK_RE.search(text)
    if not over_match:
        raise ValueError("MEASURED_OVER_BOUND constant not found in compatibility.rs")
    over_bound = [
        (m.group(1), m.group(2), int(m.group(3).replace("_", "")))
        for m in OVER_BOUND_ENTRY_RE.finditer(over_match.group(1))
    ]
    return executed, over_bound


def verify_receipts(root: Path) -> dict[str, int]:
    bundle_dir = root / "third_party" / "medscale-model-catalog-v3"
    verify_bundle(bundle_dir / "source.json", bundle_dir / "models.jsonl")
    catalog_repos = parse_catalog_repos(bundle_dir / "models.jsonl")
    catalog_set = set(catalog_repos)
    if len(catalog_repos) != 2266:
        raise ValueError(f"expected 2266 catalog entries, found {len(catalog_repos)}")

    executed, over_bound = parse_compatibility_rs(
        root / "crates" / "medscale-pack" / "src" / "compatibility.rs"
    )
    if len(executed) != 1473:
        raise ValueError(f"expected 1473 EXECUTED_MODELS entries, found {len(executed)}")
    if len(over_bound) != 262:
        raise ValueError(f"expected 262 MEASURED_OVER_BOUND entries, found {len(over_bound)}")

    exec_by_repo: dict[str, dict[str, str]] = {}
    for entry in executed:
        repo_id = entry["repo_id"]
        if repo_id not in catalog_set:
            raise ValueError(f"EXECUTED_MODELS repo {repo_id!r} missing from catalog")
        if repo_id in exec_by_repo:
            raise ValueError(f"duplicate EXECUTED_MODELS repo {repo_id!r}")
        if not HEX40_LOWER.fullmatch(entry["revision"]):
            raise ValueError(f"invalid 40-hex lowercase revision on {repo_id!r}: {entry['revision']!r}")
        exec_by_repo[repo_id] = entry

    over_seen: set[str] = set()
    for repo_id, _, size_bytes in over_bound:
        if repo_id not in catalog_set:
            raise ValueError(f"MEASURED_OVER_BOUND repo {repo_id!r} missing from catalog")
        if repo_id in over_seen:
            raise ValueError(f"duplicate MEASURED_OVER_BOUND repo {repo_id!r}")
        if repo_id in exec_by_repo:
            raise ValueError(f"repo {repo_id!r} appears in both EXECUTED_MODELS and MEASURED_OVER_BOUND")
        if size_bytes <= 0:
            raise ValueError(f"invalid size for {repo_id!r}: {size_bytes}")
        over_seen.add(repo_id)

    receipts_path = root / "evidence" / "103-local-model-catalog" / "wave_g_multifamily_execution_receipts.json"
    receipts = json.loads(receipts_path.read_text(encoding="utf-8"))
    if receipts.get("weights_retained_on_disk") is not False:
        raise ValueError("weights_retained_on_disk must be false")

    summary = receipts.get("summary")
    if not isinstance(summary, dict):
        raise ValueError("receipts summary missing")

    compat_rows = receipts.get("compatibility_registry_executed", [])
    if len(compat_rows) != 1473:
        raise ValueError(f"expected 1473 compatibility_registry_executed rows, found {len(compat_rows)}")
    for idx, row in enumerate(compat_rows):
        expected = executed[idx]
        for key in ("repo_id", "revision", "runtime", "weight_file", "evidence_run"):
            if row.get(key) != expected[key]:
                raise ValueError(
                    f"compatibility_registry_executed[{idx}].{key} mismatch: "
                    f"{row.get(key)!r} != {expected[key]!r}"
                )

    wg_qual = receipts.get("wave_g_catalog_qualification", {})
    if wg_qual.get("weights_retained_on_disk") is not False:
        raise ValueError("wave_g_catalog_qualification.weights_retained_on_disk must be false")
    wg_results = wg_qual.get("results", [])
    if len(wg_results) != 5:
        raise ValueError(f"expected 5 supplemental catalog reruns, found {len(wg_results)}")
    wg_seen: set[str] = set()
    for item in wg_results:
        repo_id = item.get("repo_id")
        if repo_id not in exec_by_repo:
            raise ValueError(f"supplemental rerun {repo_id!r} missing from EXECUTED_MODELS")
        if repo_id in wg_seen:
            raise ValueError(f"duplicate supplemental rerun repo_id {repo_id!r}")
        wg_seen.add(repo_id)
        if item.get("in_compatibility_registry") is not True:
            raise ValueError(f"supplemental rerun {repo_id!r} must set in_compatibility_registry: true")
        if item.get("verified_and_purged") is not True:
            raise ValueError(f"supplemental rerun {repo_id!r} must set verified_and_purged: true")
        rev = item.get("revision", "")
        if not HEX40_LOWER.fullmatch(rev):
            raise ValueError(f"invalid revision on {repo_id!r}: {rev!r}")
        if rev != exec_by_repo[repo_id]["revision"]:
            raise ValueError(
                f"supplemental rerun revision mismatch for {repo_id!r}: "
                f"{rev!r} != {exec_by_repo[repo_id]['revision']!r}"
            )
        for fname, fmeta in item.get("files", {}).items():
            sha = fmeta.get("sha256", "")
            if not SHA256_LOWER.fullmatch(sha):
                raise ValueError(f"invalid sha256 for {repo_id!r}/{fname}: {sha!r}")

    asr = receipts.get("wave_g_asr_qualification", {})
    asr_repo = asr.get("repo_id")
    if not isinstance(asr_repo, str) or asr_repo in exec_by_repo:
        raise ValueError(f"invalid external ASR repo_id {asr_repo!r}")
    if not HEX40_LOWER.fullmatch(asr.get("revision", "")):
        raise ValueError(f"invalid ASR revision: {asr.get('revision')!r}")
    if asr.get("verified_and_purged") is not True:
        raise ValueError("wave_g_asr_qualification.verified_and_purged must be true")

    fam_models = receipts.get("wave_g_runtime_families_qualification", {}).get("models", [])
    if len(fam_models) != 3:
        raise ValueError(f"expected 3 external runtime-family models, found {len(fam_models)}")
    external_repos = {asr_repo}
    for m in fam_models:
        repo_id = m.get("repository")
        if not isinstance(repo_id, str) or repo_id in exec_by_repo or repo_id in external_repos:
            raise ValueError(f"invalid or duplicate external family repository {repo_id!r}")
        if not HEX40_LOWER.fullmatch(m.get("revision", "")):
            raise ValueError(f"invalid family revision for {repo_id!r}: {m.get('revision')!r}")
        if not SHA256_LOWER.fullmatch(m.get("source_sha256", "")):
            raise ValueError(f"invalid source_sha256 for {repo_id!r}")
        external_repos.add(repo_id)

    unique_total = len(exec_by_repo.keys() | external_repos)
    total_receipts = len(compat_rows) + len(wg_results) + len(external_repos)
    expected_summary = {
        "compatibility_executed_models": 1473,
        "unique_catalog_executed_models": 1473,
        "unique_external_multifamily_models": 4,
        "total_unique_executed_models": 1477,
        "supplemental_deep_telemetry_reruns": 5,
        "total_execution_receipts": 1482,
        "clinically_validated_models": 0,
        "catalog_and_onnx_executed": 5,
        "asr_executed": 1,
        "runtime_families_executed": 3,
        "total_executed_checkpoints": 1482,
    }
    for key, val in expected_summary.items():
        if summary.get(key) != val:
            raise ValueError(f"summary.{key} mismatch: {summary.get(key)!r} != {val!r}")
    families = summary.get("distinct_runtime_families")
    if not isinstance(families, list) or len(families) != 7 or len(set(families)) != 7:
        raise ValueError(f"invalid summary.distinct_runtime_families: {families!r}")
    if unique_total != 1477 or total_receipts != 1482:
        raise ValueError(f"computed counts mismatch: unique={unique_total} receipts={total_receipts}")

    return {
        "catalog_models": len(catalog_repos),
        "unique_catalog_executed_models": len(exec_by_repo),
        "unique_external_multifamily_models": len(external_repos),
        "total_unique_executed_models": unique_total,
        "supplemental_deep_telemetry_reruns": len(wg_results),
        "total_execution_receipts": total_receipts,
        "measured_over_bound": len(over_bound),
        "clinically_validated_models": 0,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Verify MedScale execution receipts without network")
    parser.add_argument("--root", type=Path, default=ROOT, help="Repository root directory")
    args = parser.parse_args()
    counts = verify_receipts(args.root)
    print(
        "PASS: execution receipts verified: "
        f"{counts['catalog_models']} catalog, "
        f"{counts['total_unique_executed_models']} unique executed "
        f"({counts['unique_catalog_executed_models']} catalog + {counts['unique_external_multifamily_models']} external), "
        f"{counts['supplemental_deep_telemetry_reruns']} catalog reruns, "
        f"{counts['total_execution_receipts']} receipts, "
        f"{counts['measured_over_bound']} over-bound, "
        f"{counts['clinically_validated_models']} clinically validated"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
