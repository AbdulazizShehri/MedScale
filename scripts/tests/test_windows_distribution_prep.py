from __future__ import annotations

from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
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
    assert ".Id +" not in ps1
    assert "Get-Process -Name 'msedgewebview2'" not in ps1
    assert 'Get-Process -Name "msedgewebview2"' not in ps1
    assert "GetPackageFullName" in ps1
    assert "GetProcessUserSid" in ps1
    assert "Stop-PackagedAppTree" in ps1
    assert "Test-MsixQualificationAcceptance" in ps1
    assert "LocalPortableZipPath" in ps1
    assert "MsixQuadVersion" in ps1
    assert "Resolve-MsixPackageFromReceipt" in ps1
    assert "$protectedPids" in ps1
    assert "if ($protectedPids.Contains($targetPid))" in ps1


def test_msix_qualification_helpers_powershell_matrix() -> None:
    shells = [name for name in ("pwsh", "powershell") if shutil.which(name)]
    if os.name == "nt":
        assert shells, "Expected pwsh or powershell on Windows"
    elif not shells:
        pytest.skip("No PowerShell executable installed on non-Windows host")

    helpers = str(REPO_ROOT / "scripts" / "msix_qualification_helpers.ps1")
    qualify = str(REPO_ROOT / "scripts" / "qualify_msix_package_identity.ps1")

    ps_test = r"""
$ErrorActionPreference = 'Stop'
foreach ($scriptFile in @($env:HELPERS_PS1, $env:QUALIFY_PS1)) {
    $tokens = $null
    $errors = $null
    [void][System.Management.Automation.Language.Parser]::ParseFile($scriptFile, [ref]$tokens, [ref]$errors)
    if ($errors -and $errors.Count -gt 0) {
        throw "PowerShell syntax error in ${scriptFile}: $($errors[0].Message)"
    }
}

. $env:HELPERS_PS1

# 1. Zero, one, and multiple process cases (reproducing the former [int] + [object[]] op_Addition trap).
$empty0 = @()
$oneProc = @([pscustomobject]@{ Id = 101 })
$twoProcs = @([pscustomobject]@{ Id = 201 }, [pscustomobject]@{ Id = 202 })
$cimProcs = @([pscustomobject]@{ ProcessId = 101 }, [pscustomobject]@{ ProcessId = 303 })

$r00 = ConvertTo-ProcessIdArray $empty0 $empty0
$r01 = ConvertTo-ProcessIdArray $empty0 $oneProc
$r02 = ConvertTo-ProcessIdArray $empty0 $twoProcs
$r10 = ConvertTo-ProcessIdArray $oneProc $empty0
$r11 = ConvertTo-ProcessIdArray $oneProc ([pscustomobject]@{ Id = 201 })
$r12 = ConvertTo-ProcessIdArray $oneProc $twoProcs
$rDup = ConvertTo-ProcessIdArray $oneProc $twoProcs $cimProcs $null 0 -5

if (($r00 -join ',') -ne '') { throw "0+0 failed: $($r00 -join ',')" }
if (($r01 -join ',') -ne '101') { throw "0+1 failed: $($r01 -join ',')" }
if (($r02 -join ',') -ne '201,202') { throw "0+2 failed: $($r02 -join ',')" }
if (($r10 -join ',') -ne '101') { throw "1+0 failed: $($r10 -join ',')" }
if (($r11 -join ',') -ne '101,201') { throw "1+1 must not add scalars: $($r11 -join ',')" }
if (($r12 -join ',') -ne '101,201,202') { throw "1+2 failed: $($r12 -join ',')" }
if (($rDup -join ',') -ne '101,201,202,303') { throw "dedup failed: $($rDup -join ',')" }

# 2. Process-tree scoping excludes unrelated msedgewebview2 processes and stops deepest children first.
$rows = @(
    [pscustomobject]@{ ProcessId = 1000; ParentProcessId = 500; Name = 'MedScale.exe' },
    [pscustomobject]@{ ProcessId = 1010; ParentProcessId = 1000; Name = 'msedgewebview2.exe' },
    [pscustomobject]@{ ProcessId = 1011; ParentProcessId = 1010; Name = 'msedgewebview2.exe' },
    [pscustomobject]@{ ProcessId = 9000; ParentProcessId = 8000; Name = 'unrelated.exe' },
    [pscustomobject]@{ ProcessId = 9010; ParentProcessId = 9000; Name = 'msedgewebview2.exe' }
)
$tree0 = Get-ProcessTreeSnapshot -AllProcessRows $rows -RootPids @()
if ($tree0.AllTreePids.Count -ne 0) { throw 'Expected empty tree for empty roots' }

$tree = Get-ProcessTreeSnapshot -AllProcessRows $rows -RootPids @(1000)
if (($tree.AllTreePids -join ',') -ne '1000,1010,1011') { throw "Wrong tree PIDs: $($tree.AllTreePids -join ',')" }
if (($tree.WebView2TreePids -join ',') -ne '1010,1011') { throw "Wrong WebView2 tree PIDs: $($tree.WebView2TreePids -join ',')" }
if (($tree.TerminationOrder -join ',') -ne '1011,1010,1000') { throw "Wrong termination order: $($tree.TerminationOrder -join ',')" }

# 3. Package-scoped TCP filtering ignores loopback and unrelated PIDs, catches tree remote connections.
$conns = @(
    [pscustomobject]@{ OwningProcess = 1010; State = 'Established'; RemoteAddress = '127.0.0.1'; RemotePort = 8080 },
    [pscustomobject]@{ OwningProcess = 1011; State = 'Established'; RemoteAddress = '::1'; RemotePort = 8080 },
    [pscustomobject]@{ OwningProcess = 9010; State = 'Established'; RemoteAddress = '93.184.216.34'; RemotePort = 443 },
    [pscustomobject]@{ OwningProcess = 1010; State = 'Listen'; RemoteAddress = '0.0.0.0'; RemotePort = 0 }
)
$cleanRemote = Select-PackageScopedRemoteTcpConnections -Connections $conns -ScopedPids $tree.AllTreePids
if ($cleanRemote.Count -ne 0) { throw "Expected 0 remote connections, got $($cleanRemote.Count)" }

$badConn = $conns + @([pscustomobject]@{ OwningProcess = 1011; State = 'SynSent'; RemoteAddress = '198.51.100.44'; RemotePort = 443 })
$flagged = Select-PackageScopedRemoteTcpConnections -Connections $badConn -ScopedPids $tree.AllTreePids
if ($flagged.Count -ne 1 -or [int]$flagged[0].OwningProcess -ne 1011) { throw 'Failed to flag tree-scoped remote TCP connection' }

# 4. Acceptance matrix must enforce all 8 required conditions.
$passingReport = @{
    install_status               = 'PASS'
    launch_status                = 'PASS'
    package_identity_verified    = $true
    process_owner_verified       = $true
    network_observation_verified = $true
    remote_tcp_connections       = 0
    uninstall_verified           = $true
    cert_cleaned_up              = $true
    msix_deleted                 = $true
}
$ok = Test-MsixQualificationAcceptance -Report $passingReport
if (-not $ok.Passed) { throw "Expected PASS, failed: $($ok.Failures -join ';')" }

$mutations = @(
    @{ k = 'install_status'; v = 'FAIL' },
    @{ k = 'launch_status'; v = 'FAIL' },
    @{ k = 'launch_status'; v = 'LAUNCHED_NO_PERSISTENT_PID' },
    @{ k = 'package_identity_verified'; v = $false },
    @{ k = 'process_owner_verified'; v = $false },
    @{ k = 'network_observation_verified'; v = $false },
    @{ k = 'remote_tcp_connections'; v = 1 },
    @{ k = 'uninstall_verified'; v = $false },
    @{ k = 'cert_cleaned_up'; v = $false },
    @{ k = 'msix_deleted'; v = $false }
)
foreach ($m in $mutations) {
    $bad = @{} + $passingReport
    $bad[$m.k] = $m.v
    $res = Test-MsixQualificationAcceptance -Report $bad
    if ($res.Passed) { throw "Acceptance gate unexpectedly passed when $($m.k)=$($m.v)" }
}

# 5. Dynamic portable zip, layout version, and receipt-based MSIX package resolution.
$tmpRoot = Join-Path ([IO.Path]::GetTempPath()) ("msix-res-" + [guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Force -Path $tmpRoot | Out-Null
try {
    $dl = Resolve-MsixPortableZipAsset -ReleaseTag 'v0.1.0' -Version '0.1.0' -DownloadDir $tmpRoot
    if ($dl.Mode -ne 'download' -or $dl.AssetName -ne 'MedScale_0.1.0_x64-portable.zip' -or $dl.Url -notmatch '/v0\.1\.0/MedScale_0\.1\.0_x64-portable\.zip$') {
        throw "Unexpected remote portable zip resolution: $($dl | ConvertTo-Json -Compress)"
    }
    $localZip = Join-Path $tmpRoot 'MedScale_0.1.0_x64-portable.zip'
    'zip' | Set-Content -LiteralPath $localZip -Encoding ASCII
    $loc = Resolve-MsixPortableZipAsset -ReleaseTag 'v0.1.0' -Version '0.1.0-beta.1' -LocalPortableZipPath $localZip -DownloadDir $tmpRoot
    if ($loc.Mode -ne 'local' -or $loc.Path -ne (Resolve-Path -LiteralPath $localZip).Path) {
        throw "Unexpected local portable zip resolution: $($loc | ConvertTo-Json -Compress)"
    }
    if ((Resolve-MsixLayoutVersion -Version '0.1.0') -ne '0.1.0') { throw 'Default layout version mismatch' }
    if ((Resolve-MsixLayoutVersion -Version '0.1.0' -MsixQuadVersion '0.1.0.2') -ne '0.1.0.2') { throw 'Quad override mismatch' }

    $stageA = Join-Path (Join-Path $tmpRoot 'packA') 'stage'
    New-Item -ItemType Directory -Force -Path $stageA | Out-Null
    $msixA = Join-Path (Join-Path $tmpRoot 'packA') 'MedScale_0.1.0.2_x64.msix'
    'msix' | Set-Content -LiteralPath $msixA -Encoding ASCII
    @{ version = '0.1.0.2'; arch = 'x64'; msix_package = $msixA } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $stageA 'msix-layout-receipt.json') -Encoding UTF8
    $resA = Resolve-MsixPackageFromReceipt -StageDir $stageA
    if ($resA.MsixVersion -ne '0.1.0.2' -or $resA.MsixPath -ne (Resolve-Path -LiteralPath $msixA).Path) {
        throw "Unexpected receipt resolution A: $($resA | ConvertTo-Json -Compress)"
    }

    $stageB = Join-Path (Join-Path $tmpRoot 'packB') 'stage'
    New-Item -ItemType Directory -Force -Path $stageB | Out-Null
    $msixB = Join-Path (Join-Path $tmpRoot 'packB') 'MedScale_0.1.0.10_x64.msix'
    'msixB' | Set-Content -LiteralPath $msixB -Encoding ASCII
    @{ version = '0.1.0.9'; arch = 'x64'; msix_package = 'MedScale_0.1.0.9_x64.msix' } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $stageB 'qualification-receipt-0.1.0.9.json') -Encoding UTF8
    @{ version = '0.1.0.10'; arch = 'x64'; msix_package = 'MedScale_0.1.0.10_x64.msix' } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $stageB 'qualification-receipt-0.1.0.10.json') -Encoding UTF8
    $resB = Resolve-MsixPackageFromReceipt -StageDir $stageB
    if ($resB.MsixVersion -ne '0.1.0.10' -or $resB.MsixPath -ne (Resolve-Path -LiteralPath $msixB).Path) {
        throw "Unexpected qualification-receipt resolution B: $($resB | ConvertTo-Json -Compress)"
    }

    # Single-segment relative StageDir and traversal rejection checks.
    Push-Location (Join-Path $tmpRoot 'packA')
    try {
        $relRes = Resolve-MsixPackageFromReceipt -StageDir 'stage'
        if ($relRes.MsixPath -ne (Resolve-Path -LiteralPath $msixA).Path) { throw 'Relative single-segment StageDir failed' }
    } finally {
        Pop-Location
    }
    $travStage = Join-Path (Join-Path $tmpRoot 'packTrav') 'stage'
    New-Item -ItemType Directory -Force -Path $travStage | Out-Null
    @{ version = '0.1.0.2'; arch = 'x64'; msix_package = '..\packA\MedScale_0.1.0.2_x64.msix' } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $travStage 'msix-layout-receipt.json') -Encoding UTF8
    $travRejected = $false
    try {
        [void](Resolve-MsixPackageFromReceipt -StageDir $travStage)
    } catch {
        $travRejected = $true
    }
    if (-not $travRejected) { throw 'Expected path traversal rejection in Resolve-MsixPackageFromReceipt' }
    if ((Select-PackageScopedRemoteTcpConnections -Connections @([pscustomobject]@{ OwningProcess = 1011; State = '3'; RemoteAddress = '198.51.100.44'; RemotePort = 443 }) -ScopedPids $tree.AllTreePids).Count -ne 1) {
        throw 'Expected numeric SynSent state 3 to be flagged'
    }
    if ($null -ne (ConvertTo-ProcessCreationUtc $null) -or $null -ne (ConvertTo-ProcessCreationUtc ([pscustomobject]@{ Name = 'no_ts' }))) {
        throw 'Expected missing CreationDate to resolve to null'
    }
    if ((ConvertTo-ProcessCreationUtc ([pscustomobject]@{ CreationDate = '2026-12-04T11:47:20Z' })).Year -ne 2026) {
        throw 'Expected ISO CreationDate string to parse to UTC DateTime'
    }
    $tRoot = [DateTime]::SpecifyKind([DateTime]'2026-12-04T11:47:20', [DateTimeKind]::Utc)
    $tStale = $tRoot.AddMinutes(-15)
    $tChild = $tRoot.AddSeconds(2)
    $pidReuseRows = @(
        [pscustomobject]@{ ProcessId = 5000; ParentProcessId = 100; CreationDate = $tRoot; Name = 'MedScale.exe' },
        [pscustomobject]@{ ProcessId = 777; ParentProcessId = 5000; CreationDate = $tStale; Name = 'pwsh.exe' },
        [pscustomobject]@{ ProcessId = 5001; ParentProcessId = 5000; CreationDate = $tChild; Name = 'msedgewebview2.exe' }
    )
    $pidReuseTree = Get-ProcessTreeSnapshot -AllProcessRows $pidReuseRows -RootPids @(5000)
    if ($pidReuseTree.AllTreePids -contains 777) {
        throw 'Expected Get-ProcessTreeSnapshot to ignore stale pre-root CreationDate child link from recycled PID'
    }
    if (-not ($pidReuseTree.WebView2TreePids -contains 5001)) {
        throw 'Expected Get-ProcessTreeSnapshot to keep valid post-root WebView2 child'
    }
} finally {
    Remove-Item -LiteralPath $tmpRoot -Recurse -Force -ErrorAction SilentlyContinue
}
Write-Output 'POWERSHELL_MATRIX_PASS'
"""

    env = dict(os.environ)
    env["HELPERS_PS1"] = helpers
    env["QUALIFY_PS1"] = qualify
    for shell in shells:
        proc = subprocess.run(
            [shell, "-NoProfile", "-NonInteractive", "-Command", ps_test],
            capture_output=True,
            text=True,
            env=env,
            timeout=60,
        )
        assert proc.returncode == 0, f"{shell} failed ({proc.returncode}): stdout={proc.stdout!r} stderr={proc.stderr!r}"
        assert "POWERSHELL_MATRIX_PASS" in proc.stdout
