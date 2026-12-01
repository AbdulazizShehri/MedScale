from __future__ import annotations

from hashlib import sha256
import json
import os
from pathlib import Path
import struct
import sys
from unittest import mock
import xml.etree.ElementTree as ET
import zlib

import pytest

SCRIPT_DIR = Path(__file__).resolve().parents[1]
REPO_ROOT = SCRIPT_DIR.parent
sys.path.insert(0, str(SCRIPT_DIR))
import prepare_msix_layout  # noqa: E402


def _make_png(width: int, height: int) -> bytes:
    """Generate a minimal valid PNG image of exact pixel dimensions."""
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    raw = b"\x00" + (b"\x00\x00\x00" * width)
    idat = zlib.compress(raw * height)

    def _chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    return prepare_msix_layout.PNG_SIGNATURE + _chunk(b"IHDR", ihdr) + _chunk(b"IDAT", idat) + _chunk(b"IEND", b"")


def test_semver_to_msix_version_conversion_and_validation() -> None:
    assert prepare_msix_layout.semver_to_msix_version("0.1.0-beta.1") == "0.1.0.0"
    assert prepare_msix_layout.semver_to_msix_version("1.2.3+build.4") == "1.2.3.0"
    assert prepare_msix_layout.semver_to_msix_version("0.1.0.2") == "0.1.0.2"
    for bad in ("v0.1.0", "01.02.03", "0.1.0\n", "70000.0.0", "0.1.0\x00beta", ""):
        with pytest.raises(ValueError):
            prepare_msix_layout.semver_to_msix_version(bad)


def test_prepare_msix_layout_stages_valid_unsigned_package_x64_and_arm64(tmp_path: Path) -> None:
    fake_exe = tmp_path / "medscale-desktop-tauri.exe"
    fake_exe.write_bytes(b"MZ-synthetic-test-binary")
    icons_dir = REPO_ROOT / "apps" / "desktop-tauri" / "src-tauri" / "icons"

    for idx, arch in enumerate(("x64", "arm64")):
        out_dir = tmp_path / f"msix-out-{arch}"
        receipt = prepare_msix_layout.prepare_msix_layout(
            exe_path=fake_exe,
            icons_dir=icons_dir,
            out_dir=out_dir,
            version="0.1.0-beta.1",
            arch=arch,
            publisher_display="MedScale & Co <Preview> 'Test'",
        )

        assert receipt["status"] == "PREPARED_LAYOUT_ONLY"
        assert receipt["signed"] is False
        assert receipt["store_published"] is False
        assert receipt["version"] == "0.1.0.0"
        assert receipt["arch"] == arch
        assert (out_dir / "MedScale.exe").read_bytes() == b"MZ-synthetic-test-binary"
        expected_exe_sha = sha256(b"MZ-synthetic-test-binary").hexdigest()
        assert receipt["executable_sha256"] == expected_exe_sha

        for asset_name in (
            "StoreLogo.png",
            "Square44x44Logo.png",
            "Square150x150Logo.png",
            "Wide310x150Logo.png",
        ):
            asset_path = out_dir / "Assets" / asset_name
            assert asset_path.is_file()
            assert receipt["assets_sha256"][f"Assets/{asset_name}"] == sha256(asset_path.read_bytes()).hexdigest()

        manifest = out_dir / "AppxManifest.xml"
        text = manifest.read_text(encoding="utf-8")
        assert "__MSIX_" not in text
        assert receipt["manifest_sha256"] == sha256(manifest.read_bytes()).hexdigest()
        root = ET.fromstring(text)
        ns = {"appx": prepare_msix_layout.APPX_NS, "rescap": prepare_msix_layout.RESCAP_NS}
        ident = root.find("appx:Identity", ns)
        assert ident is not None
        assert ident.attrib["Version"] == "0.1.0.0"
        assert ident.attrib["ProcessorArchitecture"] == arch
        assert ident.attrib["Name"] == "MedScale.Desktop.Preview"
        assert root.findtext("appx:Properties/appx:PublisherDisplayName", namespaces=ns) == "MedScale & Co <Preview> 'Test'"
        assert root.find(".//rescap:Capability[@Name='runFullTrust']", ns) is not None

        receipt_disk = json.loads((out_dir / "msix-layout-receipt.json").read_text(encoding="utf-8"))
        assert receipt_disk == receipt
        assert idx >= 0


def test_prepare_msix_layout_cli_and_pack_paths(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    exe = tmp_path / "MedScale.exe"
    exe.write_bytes(b"MZ-cli")
    store_icons = tmp_path / "store-icons"
    store_icons.mkdir()
    (store_icons / "StoreLogo.png").write_bytes(_make_png(50, 50))
    (store_icons / "Square44x44Logo.png").write_bytes(_make_png(44, 44))
    (store_icons / "Square150x150Logo.png").write_bytes(_make_png(150, 150))
    (store_icons / "Wide310x150Logo.png").write_bytes(_make_png(310, 150))

    out_cli = tmp_path / "out-cli"
    rc = prepare_msix_layout.main(
        [
            "--exe",
            str(exe),
            "--icons-dir",
            str(store_icons),
            "--out-dir",
            str(out_cli),
            "--version",
            "0.1.0-beta.1",
        ]
    )
    assert rc == 0
    printed = json.loads(capsys.readouterr().out)
    assert printed["version"] == "0.1.0.0"

    # --pack fails loudly when MakeAppx.exe is absent, and invokes it cleanly when present.
    out_pack = tmp_path / "out-pack"
    with mock.patch("prepare_msix_layout.find_makeappx", return_value=None):
        with pytest.raises(RuntimeError, match="MakeAppx"):
            prepare_msix_layout.prepare_msix_layout(
                exe_path=exe, icons_dir=store_icons, out_dir=out_pack, version="0.1.0-beta.1", pack=True
            )

    out_pack2 = tmp_path / "out-pack2"
    with (
        mock.patch("prepare_msix_layout.shutil.which", return_value="C:/sdk/MakeAppx.exe"),
        mock.patch("prepare_msix_layout.subprocess.run") as run_mock,
    ):
        receipt = prepare_msix_layout.prepare_msix_layout(
            exe_path=exe, icons_dir=store_icons, out_dir=out_pack2, version="0.1.0-beta.1", pack=True
        )
        run_mock.assert_called_once()
        assert receipt["msix_package"].endswith("MedScale_0.1.0.0_x64.msix")

    # Default checked-in Store assets (packaging/windows-msix/assets) are staged when --icons-dir is omitted.
    out_default = tmp_path / "out-default-assets"
    rc_default = prepare_msix_layout.main(
        [
            "--exe",
            str(exe),
            "--out-dir",
            str(out_default),
            "--version",
            "0.1.0-beta.1",
        ]
    )
    assert rc_default == 0
    _ = json.loads(capsys.readouterr().out)
    assert prepare_msix_layout._read_png_dimensions(out_default / "Assets" / "StoreLogo.png") == (50, 50)
    assert prepare_msix_layout._read_png_dimensions(out_default / "Assets" / "Square44x44Logo.png") == (44, 44)
    assert prepare_msix_layout._read_png_dimensions(out_default / "Assets" / "Square150x150Logo.png") == (150, 150)
    assert prepare_msix_layout._read_png_dimensions(out_default / "Assets" / "Wide310x150Logo.png") == (310, 150)

    # find_makeappx falls back to newest Windows Kits 10 bin/<arch>/makeappx.exe when PATH lacks it.
    fake_sdk_root = tmp_path / "Program Files (x86)"
    old_ver = fake_sdk_root / "Windows Kits" / "10" / "bin" / "10.0.19041.0" / "x64"
    new_ver = fake_sdk_root / "Windows Kits" / "10" / "bin" / "10.0.26100.0" / "arm64"
    old_ver.mkdir(parents=True)
    new_ver.mkdir(parents=True)
    (old_ver / "makeappx.exe").write_bytes(b"MZ")
    (new_ver / "makeappx.exe").write_bytes(b"MZ")
    with (
        mock.patch("prepare_msix_layout.shutil.which", return_value=None),
        mock.patch("prepare_msix_layout.os.name", "nt"),
        mock.patch.dict(prepare_msix_layout.os.environ, {"ProgramFiles(x86)": str(fake_sdk_root)}),
    ):
        found = prepare_msix_layout.find_makeappx("arm64")
        assert found == str(new_ver / "makeappx.exe")


def test_prepare_msix_layout_rejects_bad_inputs_traversal_and_invalid_xml(tmp_path: Path) -> None:
    icons_dir = REPO_ROOT / "apps" / "desktop-tauri" / "src-tauri" / "icons"
    exe = tmp_path / "app.exe"
    exe.write_bytes(b"MZ")

    with pytest.raises(FileNotFoundError):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=tmp_path / "missing.exe", icons_dir=icons_dir, out_dir=tmp_path / "o1", version="0.1.0"
        )
    with pytest.raises(FileNotFoundError):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=exe, icons_dir=tmp_path / "no-icons", out_dir=tmp_path / "o2", version="0.1.0"
        )
    with pytest.raises(FileNotFoundError):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=exe,
            icons_dir=icons_dir,
            out_dir=tmp_path / "o3",
            version="0.1.0",
            template_path=tmp_path / "missing.xml",
        )
    with pytest.raises(ValueError):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=exe, icons_dir=icons_dir, out_dir=tmp_path / "o4", version="0.1.0", arch="x86"
        )
    with pytest.raises(ValueError):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=exe, icons_dir=icons_dir, out_dir=tmp_path, version="0.1.0"
        )
    for bad_id in ("", "../evil", "bad name", "a..b"):
        with pytest.raises(ValueError):
            prepare_msix_layout.prepare_msix_layout(
                exe_path=exe, icons_dir=icons_dir, out_dir=tmp_path / "o5", version="0.1.0", identity_name=bad_id
            )
    for bad_pub in ("", "PENDING_WITHOUT_CN", "CN=Bad\x00Pub", "CN=Bad\nPub"):
        with pytest.raises(ValueError):
            prepare_msix_layout.prepare_msix_layout(
                exe_path=exe, icons_dir=icons_dir, out_dir=tmp_path / "o6", version="0.1.0", publisher=bad_pub
            )

    # Missing icon in empty icon directory fails without leaving staged outputs.
    empty_icons = tmp_path / "empty-icons"
    empty_icons.mkdir()
    missing_icon_out = tmp_path / "o7"
    with pytest.raises(FileNotFoundError):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=exe, icons_dir=empty_icons, out_dir=missing_icon_out, version="0.1.0"
        )
    assert not missing_icon_out.exists()

    # Non-empty out_dir rejected cleanly.
    stale_out = tmp_path / "stale-out"
    stale_out.mkdir()
    (stale_out / "stale.txt").write_text("leftover", encoding="utf-8")
    with pytest.raises(ValueError, match="empty"):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=exe, icons_dir=icons_dir, out_dir=stale_out, version="0.1.0"
        )

    # --pack rejects square icon artwork as Wide310x150Logo.
    with pytest.raises(ValueError, match="Wide310x150Logo"):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=exe, icons_dir=icons_dir, out_dir=tmp_path / "o8", version="0.1.0", pack=True
        )

    # Invalid template XML fails before creating out_dir.
    bad_tmpl = tmp_path / "bad.xml"
    bad_tmpl.write_text("<Package>missing placeholders</Package>", encoding="utf-8")
    bad_out = tmp_path / "o9"
    with pytest.raises(ValueError, match="placeholder"):
        prepare_msix_layout.prepare_msix_layout(
            exe_path=exe, icons_dir=icons_dir, out_dir=bad_out, version="0.1.0", template_path=bad_tmpl
        )
    assert not bad_out.exists()

    # Symlinked icon source outside icons_dir rejected (when symlink creation is permitted).
    outside = tmp_path / "outside.png"
    outside.write_bytes(_make_png(50, 50))
    sym_icons = tmp_path / "sym-icons"
    sym_icons.mkdir()
    try:
        os.symlink(outside, sym_icons / "StoreLogo.png")
    except OSError:
        pass
    else:
        with pytest.raises(ValueError, match="symlink"):
            prepare_msix_layout.prepare_msix_layout(
                exe_path=exe, icons_dir=sym_icons, out_dir=tmp_path / "o10", version="0.1.0"
            )


def test_templates_and_signpath_policy_stay_non_publishing() -> None:
    tmpl = (REPO_ROOT / "packaging" / "windows-msix" / "AppxManifest.template.xml").read_text(encoding="utf-8")
    assert 'BackgroundColor="#080808"' in tmpl
    assert "CN=PENDING_MICROSOFT_PARTNER_CENTER_SUBJECT" in tmpl or "__MSIX_PUBLISHER__" in tmpl

    policy_path = REPO_ROOT / "packaging" / "signpath" / "signpath-policy.json"
    policy = json.loads(policy_path.read_text(encoding="utf-8"))
    assert policy["schema"] == "medscale.signpath-prep.v1"
    assert policy["status"] == "PREPARED_NOT_ACTIVE"
    assert policy["currentSigningState"] == "UNSIGNED_OR_ADHOC"
    assert policy["autoPublish"] is False
    assert policy["trustedBuildEnvironment"]["requireImmutableSourceSha"] is True
    assert policy["verificationRequirements"]["requireFounderExplicitApproval"] is True


def test_verify_signpath_readiness_and_ephemeral_ps1_guard() -> None:
    import verify_signpath_readiness  # noqa: E402

    summary = verify_signpath_readiness.verify_signpath_readiness(REPO_ROOT)
    assert summary["signpath_status"] == "PREPARED_NOT_ACTIVE"
    assert summary["auto_publish"] is False
    assert summary["published_release_tag"] == "v0.1.0-beta.1"
    assert summary["webpki_roots_disclosed"] is True

    ps1 = (REPO_ROOT / "scripts" / "qualify_msix_package_identity.ps1").read_text(encoding="utf-8")
    assert "$env:GITHUB_ACTIONS -ne 'true'" in ps1
    assert "$env:MEDSCALE_ALLOW_EPHEMERAL_RUNNER_CERT -ne '1'" in ps1
