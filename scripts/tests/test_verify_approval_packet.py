#!/usr/bin/env python3
from pathlib import Path
import sys

SCRIPTS_DIR = Path(__file__).resolve().parents[1]
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

from verify_approval_packet import (  # noqa: E402
    PLATFORM_SPECS,
    build_approval_lines,
    extract_13_platforms,
    validate_approval_text,
)


def _sample_inventory() -> dict:
    artifacts = []
    for idx, (_key, plat, arch, kind, allowed) in enumerate(PLATFORM_SPECS):
        signing = "ad-hoc (not Developer ID, not notarized)" if kind == "dmg" else "unsigned"
        assert signing.split(" ")[0] in allowed
        digest = f"{0xA0 + idx:02x}" * 32
        artifacts.append(
            {
                "name": f"fixture-{plat}-{arch}-{kind}",
                "platform": plat,
                "arch": arch,
                "kind": kind,
                "size": 2_000_000 + idx,
                "sha256": digest,
                "signing": signing,
            }
        )
    return {"version": "0.1.0", "source_sha": "b" * 40, "artifacts": artifacts}


def test_valid_27_line_packet_passes() -> None:
    inv = _sample_inventory()
    plats = extract_13_platforms(inv)
    text = "\n".join(build_approval_lines("v0.1.0", inv["source_sha"], plats))
    assert validate_approval_text(text, "v0.1.0", inv["source_sha"], plats) == []


def test_rejects_65_hex_malformed_digest() -> None:
    inv = _sample_inventory()
    plats = extract_13_platforms(inv)
    lines = build_approval_lines("v0.1.0", inv["source_sha"], plats)
    # Append one extra hex digit to linux-arm64-deb line
    target = f"APPROVE {plats['linux-arm64-deb']['sha256']}"
    lines = [ln + "a" if ln == target else ln for ln in lines]
    errors = validate_approval_text("\n".join(lines), "v0.1.0", inv["source_sha"], plats)
    assert any("length=65" in err for err in errors), errors


def test_rejects_macos_cli_claiming_adhoc() -> None:
    inv = _sample_inventory()
    plats = extract_13_platforms(inv)
    lines = build_approval_lines("v0.1.0", inv["source_sha"], plats)
    lines = [
        "SIGNING cli-macos-arm64 ad-hoc" if ln == "SIGNING cli-macos-arm64 unsigned" else ln
        for ln in lines
    ]
    errors = validate_approval_text("\n".join(lines), "v0.1.0", inv["source_sha"], plats)
    assert any("cli-macos-arm64" in err for err in errors), errors


def test_rejects_uppercase_sha_and_duplicates() -> None:
    inv = _sample_inventory()
    plats = extract_13_platforms(inv)
    lines = build_approval_lines("v0.1.0", inv["source_sha"], plats)
    first_approve = f"APPROVE {plats['windows']['sha256']}"
    second_approve = f"APPROVE {plats['windows-portable']['sha256']}"
    dup_lines = [first_approve if ln == second_approve else ln for ln in lines]
    errors = validate_approval_text("\n".join(dup_lines), "v0.1.0", inv["source_sha"], plats)
    assert any("Duplicate APPROVE" in err for err in errors), errors

    upper_inv = _sample_inventory()
    upper_inv["artifacts"][0]["sha256"] = upper_inv["artifacts"][0]["sha256"].upper()
    try:
        extract_13_platforms(upper_inv)
    except ValueError as exc:
        assert "malformed sha256" in str(exc)
    else:
        raise AssertionError("Expected ValueError on uppercase sha256 in inventory")
