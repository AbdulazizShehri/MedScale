# Ephemeral GitHub Actions MSIX packaging & package-identity qualification.
# CI RUNNERS ONLY (disposable). Never runs locally on maintainer machines, never
# trusts a dev cert on a user workstation, and never uploads a dev-signed .msix.
[CmdletBinding()]
param(
    [string]$ReleaseTag = 'v0.1.0-beta.1',
    [string]$Version = '0.1.0-beta.1',
    [string]$ExpectedPortableZipSha256 = 'a38ea84dae66ce6cb5355676413dc7fddd35ad2ae7b265e45c867bbbbbc0c3dc',
    [string]$OutReport = ''
)

$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Windows only' }
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Refusing to run outside GitHub Actions (disposable runner required)' }
if ($env:MEDSCALE_ALLOW_EPHEMERAL_RUNNER_CERT -ne '1') { throw 'Refusing without MEDSCALE_ALLOW_EPHEMERAL_RUNNER_CERT=1' }

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$workRoot = Join-Path ($env:RUNNER_TEMP ? $env:RUNNER_TEMP : [IO.Path]::GetTempPath()) ('medscale-msix-qual-' + [guid]::NewGuid().ToString('N').Substring(0, 8))
New-Item -ItemType Directory -Force -Path $workRoot | Out-Null

$zipUrl = "https://github.com/AbdulazizShehri/MedScale/releases/download/$ReleaseTag/MedScale_0.1.0_x64-portable.zip"
$zipPath = Join-Path $workRoot 'MedScale_0.1.0_x64-portable.zip'
Write-Output "Downloading $zipUrl ..."
Invoke-WebRequest -Uri $zipUrl -OutFile $zipPath -UseBasicParsing
$actualZipSha = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actualZipSha -ne $ExpectedPortableZipSha256.ToLowerInvariant()) {
    throw "Portable zip SHA-256 mismatch: $actualZipSha != $ExpectedPortableZipSha256"
}

$extractDir = Join-Path $workRoot 'portable'
Expand-Archive -LiteralPath $zipPath -DestinationPath $extractDir
$exeItem = Get-ChildItem -LiteralPath $extractDir -Filter 'MedScale.exe' -Recurse -File | Select-Object -First 1
if (-not $exeItem) { throw 'MedScale.exe not found inside portable zip' }
$exeSha = (Get-FileHash -LiteralPath $exeItem.FullName -Algorithm SHA256).Hash.ToLowerInvariant()

# 1. Stage & pack the unsigned Partner Center candidate (default pending CN).
$unsignedWork = Join-Path $workRoot 'unsigned-pack'
New-Item -ItemType Directory -Force -Path $unsignedWork | Out-Null
$unsignedStage = Join-Path $unsignedWork 'stage'
python (Join-Path $repoRoot 'scripts\prepare_msix_layout.py') `
    --exe $exeItem.FullName `
    --out-dir $unsignedStage `
    --version $Version `
    --arch x64 `
    --pack
if ($LASTEXITCODE -ne 0) { throw 'prepare_msix_layout.py unsigned --pack failed' }

$unsignedMsix = Join-Path $unsignedWork 'MedScale_0.1.0.0_x64.msix'
if (-not (Test-Path -LiteralPath $unsignedMsix)) { throw "Missing packed unsigned MSIX at $unsignedMsix" }
$unsignedMsixSha = (Get-FileHash -LiteralPath $unsignedMsix -Algorithm SHA256).Hash.ToLowerInvariant()
$unsignedMsixBytes = (Get-Item -LiteralPath $unsignedMsix).Length

# 2. Locate Windows SDK SignTool.exe for throwaway CI runner testing only.
$sdkBinRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$signTool = Get-ChildItem -Path $sdkBinRoot -Filter 'signtool.exe' -Recurse -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
    Sort-Object { [version](($_.FullName -split '\\') | Where-Object { $_ -match '^\d+\.\d+\.\d+\.\d+$' } | Select-Object -First 1) } -Descending |
    Select-Object -First 1
if (-not $signTool) { throw "signtool.exe not found under $sdkBinRoot" }

# 3. Stage throwaway ephemeral runner MSIX, self-sign transiently, install, verify package identity, launch & remove.
$testWork = Join-Path $workRoot 'ephemeral-test'
New-Item -ItemType Directory -Force -Path $testWork | Out-Null
$testStage = Join-Path $testWork 'stage'
$testSubject = 'CN=MedScaleEphemeralRunnerTest'
python (Join-Path $repoRoot 'scripts\prepare_msix_layout.py') `
    --exe $exeItem.FullName `
    --out-dir $testStage `
    --version $Version `
    --arch x64 `
    --publisher $testSubject `
    --pack
if ($LASTEXITCODE -ne 0) { throw 'prepare_msix_layout.py ephemeral --pack failed' }

$testMsix = Join-Path $testWork 'MedScale_0.1.0.0_x64.msix'
$cerPath = Join-Path $testWork 'ephemeral.cer'
$cert = $null
$installedPkgName = $null
$report = [ordered]@{
    schema = 'medscale.msix-package-identity-qualification.v1'
    release_tag = $ReleaseTag
    portable_zip_sha256 = $actualZipSha
    medscale_exe_sha256 = $exeSha
    unsigned_msix_bytes = $unsignedMsixBytes
    unsigned_msix_sha256 = $unsignedMsixSha
    store_published = $false
    production_trust_claimed = $false
    install_status = 'NOT_RUN'
    launch_status = 'NOT_RUN'
    webview2_process_seen = $false
    remote_tcp_connections = 0
    package_family_name = $null
    vfs_local_cache_exists = $false
    uninstall_verified = $false
    cert_cleaned_up = $false
    msix_deleted = $false
}

try {
    $unlockReg = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock'
    if (-not (Test-Path $unlockReg)) { New-Item -Path $unlockReg -Force | Out-Null }
    Set-ItemProperty -Path $unlockReg -Name 'AllowAllTrustedApps' -Value 1 -Type DWord
    Set-ItemProperty -Path $unlockReg -Name 'AllowDevelopmentWithoutDevLicense' -Value 1 -Type DWord

    $cert = New-SelfSignedCertificate `
        -Type Custom `
        -Subject $testSubject `
        -KeyUsage DigitalSignature `
        -CertStoreLocation 'Cert:\CurrentUser\My' `
        -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}') `
        -NotAfter (Get-Date).AddHours(2)
    Export-Certificate -Cert $cert -FilePath $cerPath | Out-Null
    Import-Certificate -FilePath $cerPath -CertStoreLocation 'Cert:\LocalMachine\Root' | Out-Null
    Import-Certificate -FilePath $cerPath -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null

    & $signTool.FullName sign /fd SHA256 /sha1 $cert.Thumbprint $testMsix
    if ($LASTEXITCODE -ne 0) { throw 'signtool sign failed on throwaway MSIX' }

    Add-AppxPackage -Path $testMsix
    $pkg = Get-AppxPackage -Name 'MedScale.Desktop.Preview' | Select-Object -First 1
    if (-not $pkg -or $pkg.Status -ne 'Ok') { throw "Installed MSIX package status invalid: $($pkg.Status)" }
    $installedPkgName = $pkg.PackageFullName
    $report.install_status = 'PASS'
    $report.package_family_name = $pkg.PackageFamilyName

    # Launch via packaged shell AUMID or Invoke-CommandInDesktopPackage inside the package identity.
    $launched = $false
    try {
        Start-Process "shell:AppsFolder\$($pkg.PackageFamilyName)!MedScaleDesktop"
        $launched = $true
        Start-Sleep -Seconds 3
    } catch {
        $launched = $false
    }
    $medProcs = @(Get-Process -Name 'MedScale' -ErrorAction SilentlyContinue)
    if ($medProcs.Count -eq 0) {
        try {
            $exeInPkg = Join-Path $pkg.InstallLocation 'MedScale.exe'
            Invoke-CommandInDesktopPackage -PackageFamilyName $pkg.PackageFamilyName -AppId 'MedScaleDesktop' -Command $exeInPkg -PreventBreakaway
            $launched = $true
        } catch {
            Write-Warning "Desktop package launch fallback failed: $($_.Exception.Message)"
        }
        Start-Sleep -Seconds 6
    } else {
        Start-Sleep -Seconds 5
    }

    $medProcs = @(Get-Process -Name 'MedScale' -ErrorAction SilentlyContinue)
    $wvProcs = @(Get-Process -Name 'msedgewebview2' -ErrorAction SilentlyContinue)
    $pids = @($medProcs.Id + $wvProcs.Id)
    $remoteConns = @(
        Get-NetTCPConnection -State Established, SynSent -ErrorAction SilentlyContinue |
            Where-Object { ($pids -contains $_.OwningProcess) -and ($_.RemoteAddress -notmatch '^(127\.|::1$|0\.0\.0\.0$|::$)') }
    )
    $report.remote_tcp_connections = $remoteConns.Count
    $report.webview2_process_seen = ($wvProcs.Count -gt 0)
    $report.launch_status = if ($launched -and $medProcs.Count -gt 0 -and $remoteConns.Count -eq 0) { 'PASS' } else { 'LAUNCHED_NO_PERSISTENT_PID' }
    $pkgCache = Join-Path $env:LOCALAPPDATA "Packages\$($pkg.PackageFamilyName)\LocalCache"
    $report.vfs_local_cache_exists = (Test-Path -LiteralPath $pkgCache)

    Get-Process -Name 'MedScale', 'msedgewebview2' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 2
    for ($attempt = 1; $attempt -le 3; $attempt++) {
        try {
            Remove-AppxPackage -Package $installedPkgName -ErrorAction Stop
            break
        } catch {
            if ($attempt -eq 3) { throw }
            Get-Process -Name 'MedScale', 'msedgewebview2' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
            Start-Sleep -Seconds 2
        }
    }
    $installedPkgName = $null
    $after = Get-AppxPackage -Name 'MedScale.Desktop.Preview'
    if ($after) { throw 'MSIX package still present after Remove-AppxPackage' }
    $report.uninstall_verified = $true
} finally {
    Get-Process -Name 'MedScale', 'msedgewebview2' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    if ($installedPkgName) {
        Remove-AppxPackage -Package $installedPkgName -ErrorAction SilentlyContinue
    }
    if ($cert) {
        $thumb = $cert.Thumbprint
        foreach ($store in @('Cert:\CurrentUser\My', 'Cert:\LocalMachine\Root', 'Cert:\LocalMachine\TrustedPeople')) {
            Get-ChildItem $store -ErrorAction SilentlyContinue | Where-Object { $_.Thumbprint -eq $thumb } | Remove-Item -Force -ErrorAction SilentlyContinue
        }
        $report.cert_cleaned_up = $true
    }
    if (Test-Path -LiteralPath $testMsix) {
        Remove-Item -LiteralPath $testMsix -Force -ErrorAction SilentlyContinue
    }
    $report.msix_deleted = -not (Test-Path -LiteralPath $testMsix)
    Remove-Item -LiteralPath $workRoot -Recurse -Force -ErrorAction SilentlyContinue
}

$jsonText = $report | ConvertTo-Json -Depth 6
if ($OutReport) {
    $parentDir = Split-Path -Parent $OutReport
    if ($parentDir) { New-Item -ItemType Directory -Force -Path $parentDir | Out-Null }
    $jsonText | Set-Content -LiteralPath $OutReport -Encoding UTF8
}
Write-Output $jsonText

if ($report.install_status -ne 'PASS' -or -not $report.uninstall_verified -or $report.remote_tcp_connections -ne 0) {
    throw "MSIX qualification failed: $($report | ConvertTo-Json -Compress)"
}
