#!/usr/bin/env python3
"""Verify non-active SignPath OSS onboarding readiness invariants."""
from __future__ import annotations

import json
from pathlib import Path
import sys

REPO_ROOT = Path(__file__).resolve().parents[1]


def verify_signpath_readiness(repo_root: Path = REPO_ROOT) -> dict[str, object]:
    policy_path = repo_root / "packaging" / "signpath" / "signpath-policy.json"
    code_policy_path = repo_root / "docs" / "release" / "CODE_SIGNING_POLICY.md"
    app_packet_path = repo_root / "docs" / "release" / "SIGNPATH_APPLICATION_PACKET.md"
    manifest_path = repo_root / "web" / "src" / "lib" / "release-manifest.json"

    for path in (policy_path, code_policy_path, app_packet_path, manifest_path):
        if not path.is_file():
            raise FileNotFoundError(f"Missing SignPath readiness file: {path}")

    policy = json.loads(policy_path.read_text(encoding="utf-8"))
    if policy.get("schema") != "medscale.signpath-prep.v1":
        raise ValueError(f"Unexpected signpath-policy schema: {policy.get('schema')}")
    if policy.get("status") != "PREPARED_NOT_ACTIVE":
        raise ValueError(f"SignPath policy must stay PREPARED_NOT_ACTIVE until approved: {policy.get('status')}")
    if policy.get("autoPublish") is not False:
        raise ValueError("autoPublish must stay false in signpath-policy.json")
    if policy.get("trustedBuildEnvironment", {}).get("requireImmutableSourceSha") is not True:
        raise ValueError("requireImmutableSourceSha must be true")
    if policy.get("verificationRequirements", {}).get("requireFounderExplicitApproval") is not True:
        raise ValueError("requireFounderExplicitApproval must be true")

    code_policy = code_policy_path.read_text(encoding="utf-8")
    for required in ("PREPARED_NOT_ACTIVE", "webpki-roots", "CDLA-Permissive-2.0", "SignPath"):
        if required not in code_policy:
            raise ValueError(f"CODE_SIGNING_POLICY.md missing required clause: {required}")

    packet = app_packet_path.read_text(encoding="utf-8")
    for required in ("https://signpath.org/apply", "v0.1.0-beta.1", "https://medscale.si/download/", "CDLA-Permissive-2.0"):
        if required not in packet:
            raise ValueError(f"SIGNPATH_APPLICATION_PACKET.md missing required detail: {required}")

    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    rel = manifest.get("release")
    release_tag = rel.get("tag") if isinstance(rel, dict) else None
    if rel is not None:
        platforms = rel.get("platforms", {})
        win_signing = platforms.get("windows", {}).get("signing")
        if win_signing != "unsigned":
            raise ValueError(f"Expected windows signing=unsigned prior to SignPath onboarding, got {win_signing}")

    return {
        "schema": "medscale.signpath-readiness.v1",
        "signpath_status": policy["status"],
        "auto_publish": policy["autoPublish"],
        "published_release_tag": release_tag,
        "artifact_targets": [a.get("name") for a in policy.get("artifactConfiguration", [])],
        "webpki_roots_disclosed": True,
    }


def main() -> int:
    summary = verify_signpath_readiness()
    print(json.dumps(summary, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
