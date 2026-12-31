#!/usr/bin/env python3
"""Strict machine validator for MedScale GitHub Release approval packets.

Verifies that:
1. Artifact inventory has exact schema (1), version/tag match, source SHA, and all 13 platforms.
2. Every SHA-256 digest in the inventory, SHA256SUMS, optional local files/, and the
   27-line founder approval text is strictly 64 lowercase hexadecimal characters.
3. No duplicate APPROVE hashes or duplicate SIGNING platform keys exist, and each SIGNING
   state matches the inventory and release-verify expectations (`cli-macos-*` -> `unsigned`,
   `macos*` DMG -> `ad-hoc` or `developer-id-notarized`).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

SHA256_RE = re.compile(r"^[0-9a-f]{64}$")

PLATFORM_SPECS = [
    ("windows", "windows", "x64", "installer", {"unsigned", "authenticode"}),
    ("windows-portable", "windows", "x64", "portable", {"unsigned", "authenticode"}),
    ("macos", "macos", "arm64", "dmg", {"ad-hoc", "developer-id-notarized"}),
    ("macos-intel", "macos", "x64", "dmg", {"ad-hoc", "developer-id-notarized"}),
    ("linux-deb", "linux", "x64", "deb", {"unsigned"}),
    ("linux-arm64-deb", "linux", "arm64", "deb", {"unsigned"}),
    ("linux-appimage", "linux", "x64", "appimage", {"unsigned"}),
    ("linux-arm64-appimage", "linux", "arm64", "appimage", {"unsigned"}),
    ("cli-windows-x64", "cli", "x86_64-pc-windows-msvc", "cli", {"unsigned", "authenticode"}),
    ("cli-macos-arm64", "cli", "aarch64-apple-darwin", "cli", {"unsigned"}),
    ("cli-macos-x64", "cli", "x86_64-apple-darwin", "cli", {"unsigned"}),
    ("cli-linux-x64", "cli", "x86_64-unknown-linux-gnu", "cli", {"unsigned"}),
    ("cli-linux-arm64", "cli", "aarch64-unknown-linux-gnu", "cli", {"unsigned"}),
]


def _normalize_signing(raw: str) -> str:
    if raw == "unsigned":
        return "unsigned"
    if raw.startswith("ad-hoc"):
        return "ad-hoc"
    if raw in {"authenticode", "developer-id-notarized"}:
        return raw
    raise ValueError(f"Unsupported signing descriptor in inventory: {raw!r}")


def _sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_sha256sums(path: Path) -> dict[str, str]:
    sums: dict[str, str] = {}
    for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        line = raw.strip()
        if not line:
            continue
        m = re.match(r"^([0-9a-fA-F]+)\s+\*?(.+)$", line)
        if not m:
            raise ValueError(f"{path}:{lineno}: malformed SHA256SUMS line")
        digest = m.group(1)
        if not SHA256_RE.fullmatch(digest):
            raise ValueError(
                f"{path}:{lineno}: malformed SHA-256 {digest!r} (length={len(digest)}, expected 64 lowercase hex)"
            )
        fname = Path(m.group(2).replace("\\", "/")).name
        sums[fname] = digest
    return sums


def extract_13_platforms(inventory: dict) -> dict[str, dict]:
    by_target: dict[tuple[str, str, str], dict] = {}
    for item in inventory.get("artifacts", []):
        key = (item["platform"], item["arch"], item["kind"])
        if key in by_target:
            raise ValueError(f"Duplicate artifact entry for {key}")
        digest = str(item.get("sha256", ""))
        if not SHA256_RE.fullmatch(digest):
            raise ValueError(
                f"Inventory artifact {item.get('name')} has malformed sha256 {digest!r} (len={len(digest)})"
            )
        by_target[key] = item

    resolved: dict[str, dict] = {}
    for key, plat, arch, kind, allowed_sig in PLATFORM_SPECS:
        item = by_target.get((plat, arch, kind))
        if not item:
            raise ValueError(f"Missing required platform {key} ({plat}/{arch}/{kind})")
        sig = _normalize_signing(str(item.get("signing", "")))
        if sig not in allowed_sig:
            raise ValueError(f"{key}: invalid signing state {sig!r}; expected {sorted(allowed_sig)}")
        resolved[key] = {
            "name": item["name"],
            "sha256": str(item["sha256"]),
            "size": int(item["size"]),
            "signing": sig,
        }
    return resolved


def validate_approval_text(text: str, tag: str, source_sha: str, platforms: dict[str, dict]) -> list[str]:
    errors: list[str] = []
    lines = [ln.strip() for ln in text.replace("\r\n", "\n").split("\n") if ln.strip()]
    expected_lines = 1 + 2 * len(PLATFORM_SPECS)
    if len(lines) != expected_lines:
        errors.append(f"Expected exactly {expected_lines} non-empty approval lines, got {len(lines)}")
        return errors

    expected_header = f"RELEASE {tag} {source_sha}"
    if lines[0] != expected_header:
        errors.append(f"Header mismatch: expected {expected_header!r}, got {lines[0]!r}")

    seen_approve: set[str] = set()
    seen_signing: dict[str, str] = {}
    idx = 1
    while idx < len(lines):
        app_line = lines[idx]
        sig_line = lines[idx + 1]
        idx += 2

        if not app_line.startswith("APPROVE "):
            errors.append(f"Expected APPROVE line, got {app_line!r}")
        else:
            digest = app_line[len("APPROVE ") :].strip()
            if not SHA256_RE.fullmatch(digest):
                errors.append(
                    f"Malformed APPROVE sha256 {digest!r} (length={len(digest)}; expected 64 lowercase hex)"
                )
            elif digest in seen_approve:
                errors.append(f"Duplicate APPROVE sha256 {digest!r}")
            else:
                seen_approve.add(digest)

        parts = sig_line.split()
        if len(parts) != 3 or parts[0] != "SIGNING":
            errors.append(f"Expected 'SIGNING <platform> <state>', got {sig_line!r}")
        elif parts[1] in seen_signing:
            errors.append(f"Duplicate SIGNING entry for {parts[1]!r}")
        else:
            seen_signing[parts[1]] = parts[2]

    for key, _plat, _arch, _kind, _allowed in PLATFORM_SPECS:
        expected_sha = platforms[key]["sha256"]
        expected_sig = platforms[key]["signing"]
        if expected_sha not in seen_approve:
            errors.append(f"{key}: missing APPROVE line for {expected_sha}")
        if seen_signing.get(key) != expected_sig:
            errors.append(
                f"{key}: SIGNING state {seen_signing.get(key)!r} != expected {expected_sig!r}"
            )
    return errors


def build_approval_lines(tag: str, source_sha: str, platforms: dict[str, dict]) -> list[str]:
    out = [f"RELEASE {tag} {source_sha}"]
    for key, _plat, _arch, _kind, _allowed in PLATFORM_SPECS:
        out.append(f"APPROVE {platforms[key]['sha256']}")
        out.append(f"SIGNING {key} {platforms[key]['signing']}")
    return out


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Verify MedScale 27-line release approval packet.")
    parser.add_argument("--inventory", required=True, type=Path)
    parser.add_argument("--sha256sums", required=True, type=Path)
    parser.add_argument("--files-dir", type=Path)
    parser.add_argument("--approval-file", type=Path)
    parser.add_argument("--tag", default="")
    args = parser.parse_args(argv)

    inventory = json.loads(args.inventory.read_text(encoding="utf-8"))
    if inventory.get("schema") != 1:
        raise SystemExit(f"Unsupported inventory schema: {inventory.get('schema')!r}")
    expected_tag = f"v{inventory['version']}"
    tag = args.tag or expected_tag
    if tag != expected_tag:
        raise SystemExit(f"Requested tag {tag!r} != inventory tag {expected_tag!r}")
    source_sha = str(inventory.get("source_sha", ""))
    if not re.fullmatch(r"[0-9a-f]{40}", source_sha):
        raise SystemExit(f"Invalid source_sha: {source_sha!r}")

    platforms = extract_13_platforms(inventory)
    sums = parse_sha256sums(args.sha256sums)
    for key, meta in platforms.items():
        fname = meta["name"]
        if sums.get(fname) != meta["sha256"]:
            raise SystemExit(f"SHA256SUMS mismatch for {key} ({fname})")
        if args.files_dir is not None:
            fpath = args.files_dir / fname
            if not fpath.is_file():
                raise SystemExit(f"Missing release file {fpath}")
            disk_size = fpath.stat().st_size
            if disk_size != meta["size"]:
                raise SystemExit(f"Disk size mismatch for {fname}: {disk_size} != {meta['size']}")
            disk_sha = _sha256_file(fpath)
            if disk_sha != meta["sha256"]:
                raise SystemExit(f"Disk SHA-256 mismatch for {fname}: {disk_sha} != {meta['sha256']}")

    if args.approval_file is not None:
        errors = validate_approval_text(
            args.approval_file.read_text(encoding="utf-8"), tag, source_sha, platforms
        )
        if errors:
            for err in errors:
                print(f"ERROR: {err}", file=sys.stderr)
            return 1

    print(
        json.dumps(
            {
                "status": "PASS",
                "tag": tag,
                "source_sha": source_sha,
                "verified_platforms": len(platforms),
                "approval_checked": args.approval_file is not None,
            }
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
