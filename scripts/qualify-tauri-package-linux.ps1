# Spec 101 T101-09: Linux deb qualification. CI RUNNERS ONLY.
# Records package metadata and contents, installs with dpkg on the disposable
# runner, launch-probes under xvfb without interaction, removes the package
# and reports residue.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$ReleaseRoot,
    [string]$ReportPath = '',
    [int]$LaunchSeconds = 20
)
$ErrorActionPreference = 'Stop'
if (-not $IsLinux) { throw 'Linux only' }
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'refusing to run outside GitHub Actions (disposable runner required)' }
$manifest = Get-Content -LiteralPath (Join-Path $ReleaseRoot 'package-manifest.json') -Raw | ConvertFrom-Json
# Absolute path: apt reads a relative 'dir/file.deb' as 'package/release'.
$deb = [IO.Path]::GetFullPath((Join-Path $ReleaseRoot $manifest.installer.path))
$debs = @(Get-ChildItem -LiteralPath (Split-Path $deb) -Filter '*.deb' -File)
if ($debs.Count -ne 1 -or $debs[0].FullName -ne $deb) { throw "expected exactly the manifest .deb, found $($debs.Count) candidate(s)" }
if ((Get-FileHash -LiteralPath $deb -Algorithm SHA256).Hash.ToLowerInvariant() -ne $manifest.installer.sha256) { throw 'deb digest differs from release manifest' }
$result = [ordered]@{ source_sha = $manifest.source_sha; installer_sha256 = $manifest.installer.sha256; INSTALL = 'FAIL'; LAUNCH = 'NOT_RUN'; REINSTALL_KEEPS_DATA = 'NOT_RUN'; UNINSTALL = 'NOT_RUN'; SIGNING = 'NOT_GRANTED' }
$pkg = (& dpkg-deb --field $deb Package).Trim()
$result.package = [ordered]@{ name = $pkg; version = (& dpkg-deb --field $deb Version).Trim(); architecture = (& dpkg-deb --field $deb Architecture).Trim(); depends = (& dpkg-deb --field $deb Depends).Trim() }
$result.contents = @(& dpkg-deb --contents $deb | ForEach-Object { ($_ -split '\s+', 6)[5] })
if ((& dpkg-query -W -f '${Status}' $pkg 2>$null) -match 'installed') { throw "$pkg is already installed; refusing" }

& sudo apt-get install -y --no-install-recommends "$deb" | Out-Host
$installExit = $LASTEXITCODE
$installedFiles = @(& dpkg -L $pkg 2>$null | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })
$exe = $installedFiles | Where-Object { $_ -like '/usr/bin/*' } | Select-Object -First 1
if ($installExit -eq 0 -and $exe) { $result.INSTALL = 'PASS'; $result.installed_executable = $exe }

if ($result.INSTALL -eq 'PASS') {
    $result.LAUNCH = 'FAIL'
    $log = Join-Path ([IO.Path]::GetTempPath()) 'medscale-101-launch.log'
    $proc = Start-Process -FilePath 'xvfb-run' -ArgumentList @('-a', $exe) -PassThru -RedirectStandardError $log
    Start-Sleep -Seconds $LaunchSeconds
    $app = @(& pgrep -f $exe)
    $result.launch_detail = [ordered]@{ alive_after_seconds = $LaunchSeconds; app_pids = $app; wrapper_exited = $proc.HasExited; stderr_tail = @(Get-Content -LiteralPath $log -Tail 5 -ErrorAction SilentlyContinue) }
    if ($app.Count -gt 0) { $result.LAUNCH = 'PASS' }
    & pkill -f $exe 2>$null; Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 2

    # Read-only WebKitGTK persistence telemetry (aggregate counts only; never prints paths, names, or file contents).
    $wkFiles = 0
    $wkPersistentFiles = 0
    $wkRootsObserved = 0
    foreach ($wkRoot in @(
        "$HOME/.cache/org.medscale.desktop.preview",
        "$HOME/.local/share/webkitgtk",
        "$HOME/.local/share/org.medscale.desktop.preview/webkitgtk"
    )) {
        if (Test-Path -LiteralPath $wkRoot) {
            $wkRootsObserved++
            $files = @(Get-ChildItem -LiteralPath $wkRoot -Recurse -File -ErrorAction SilentlyContinue | Where-Object { -not $_.Attributes.HasFlag([IO.FileAttributes]::ReparsePoint) })
            $wkFiles += $files.Count
            $wkPersistentFiles += @($files | Where-Object { $_.FullName -match '(?i)(cookies|localstorage|indexeddb)' }).Count
        }
    }
    $result.webview_privacy_telemetry = [ordered]@{
        roots_observed_count = $wkRootsObserved
        webkit_storage_files = $wkFiles
        webkit_persistent_storage_files = $wkPersistentFiles
    }
    "WEBKIT_PRIVACY_TELEMETRY roots=$wkRootsObserved files=$wkFiles persistent=$wkPersistentFiles"
}

# Reinstalling the same package over itself (the path a manual update takes)
# must keep the app and the user's data. Same version, so this is not an
# upgrade test between releases.
if ($result.LAUNCH -eq 'PASS') {
    $result.REINSTALL_KEEPS_DATA = 'FAIL'
    $dataDir = "$HOME/.local/share/org.medscale.desktop.preview"
    New-Item -ItemType Directory -Path $dataDir -Force | Out-Null
    $marker = Join-Path $dataDir 'medscale-reinstall-marker.txt'
    'synthetic reinstall marker' | Set-Content -LiteralPath $marker
    & sudo apt-get install -y --reinstall --no-install-recommends "$deb" | Out-Host
    $reinstallExit = $LASTEXITCODE
    $stillInstalled = (& dpkg-query -W -f '${Status}' $pkg 2>$null) -match 'install ok installed'
    if ($reinstallExit -eq 0 -and $stillInstalled -and (Test-Path -LiteralPath $exe) -and (Test-Path -LiteralPath $marker)) { $result.REINSTALL_KEEPS_DATA = 'PASS' }
    Remove-Item -LiteralPath $marker -Force -ErrorAction SilentlyContinue
}

# Uninstall is only meaningful evidence when the package was installed.
if ($result.INSTALL -eq 'PASS') {
$result.UNINSTALL = 'FAIL'
& sudo dpkg -r $pkg | Out-Host
$removeExit = $LASTEXITCODE
$residue = @($installedFiles | Where-Object { Test-Path -LiteralPath $_ })
$result.uninstall_detail = [ordered]@{ exit_code = $removeExit; residue = $residue
    app_data = @(foreach ($d in "$HOME/.local/share/org.medscale.desktop.preview", "$HOME/.config/org.medscale.desktop.preview") { if (Test-Path -LiteralPath $d) { $d } }) }
if ($removeExit -eq 0 -and $residue.Count -eq 0) { $result.UNINSTALL = 'PASS' }
}

$json = $result | ConvertTo-Json -Depth 6
if ($ReportPath) { New-Item -ItemType Directory -Path (Split-Path $ReportPath) -Force | Out-Null; $json | Set-Content -LiteralPath $ReportPath -Encoding utf8 }
$json
"INSTALL=$($result.INSTALL) LAUNCH=$($result.LAUNCH) REINSTALL_KEEPS_DATA=$($result.REINSTALL_KEEPS_DATA) UNINSTALL=$($result.UNINSTALL) SIGNING=NOT_GRANTED"
if ($result.INSTALL -ne 'PASS' -or $result.LAUNCH -ne 'PASS' -or $result.REINSTALL_KEEPS_DATA -ne 'PASS' -or $result.UNINSTALL -ne 'PASS') { exit 1 }
# All three axes passed; do not let a stale native exit code (pkill, hdiutil detach, ...) fail the step.
exit 0
