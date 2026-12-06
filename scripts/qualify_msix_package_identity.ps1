# Ephemeral GitHub Actions MSIX packaging & package-identity qualification.
# CI RUNNERS ONLY (disposable). Never runs locally on maintainer machines, never
# trusts a dev cert on a user workstation, and never uploads a dev-signed .msix.
[CmdletBinding()]
param(
    [string]$ReleaseTag = 'v0.1.0-beta.1',
    [string]$Version = '0.1.0-beta.1',
    [string]$MsixQuadVersion = '',
    [string]$ExpectedPortableZipSha256 = 'a38ea84dae66ce6cb5355676413dc7fddd35ad2ae7b265e45c867bbbbbc0c3dc',
    [string]$LocalPortableZipPath = '',
    [string]$OutReport = ''
)

$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Windows only' }
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Refusing to run outside GitHub Actions (disposable runner required)' }
if ($env:MEDSCALE_ALLOW_EPHEMERAL_RUNNER_CERT -ne '1') { throw 'Refusing without MEDSCALE_ALLOW_EPHEMERAL_RUNNER_CERT=1' }

. (Join-Path $PSScriptRoot 'msix_qualification_helpers.ps1')

if (@(Get-Process -Name 'MedScale' -ErrorAction SilentlyContinue).Count -gt 0) {
    throw 'Pre-existing MedScale process detected; refusing'
}
if (Get-AppxPackage -Name 'MedScale.Desktop.Preview' -ErrorAction SilentlyContinue) {
    throw 'MedScale.Desktop.Preview is already installed; refusing'
}

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public static class MsixProcNative {
    private const uint PROCESS_QUERY_LIMITED_INFORMATION = 0x1000;
    private const uint TOKEN_QUERY = 0x0008;
    private const int TokenUser = 1;

    [StructLayout(LayoutKind.Sequential)]
    private struct SID_AND_ATTRIBUTES {
        public IntPtr Sid;
        public uint Attributes;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct TOKEN_USER {
        public SID_AND_ATTRIBUTES User;
    }

    public enum ActivateOptions { None = 0 }

    [ComImport, Guid("2e941141-7f97-4756-ba1d-9decde894a3d"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface IApplicationActivationManager {
        [PreserveSig]
        int ActivateApplication([In, MarshalAs(UnmanagedType.LPWStr)] string appUserModelId, [In, MarshalAs(UnmanagedType.LPWStr)] string arguments, [In] ActivateOptions options, out uint processId);
        [PreserveSig]
        int ActivateForFile([In, MarshalAs(UnmanagedType.LPWStr)] string appUserModelId, [In] IntPtr itemArray, [In, MarshalAs(UnmanagedType.LPWStr)] string verb, out uint processId);
        [PreserveSig]
        int ActivateForProtocol([In, MarshalAs(UnmanagedType.LPWStr)] string appUserModelId, [In] IntPtr itemArray, out uint processId);
    }

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern IntPtr OpenProcess(uint dwDesiredAccess, bool bInheritHandle, int dwProcessId);

    [DllImport("kernel32.dll", SetLastError = true)]
    private static extern bool CloseHandle(IntPtr hObject);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
    private static extern int GetPackageFullName(IntPtr hProcess, ref int packageFullNameLength, StringBuilder packageFullName);

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool OpenProcessToken(IntPtr ProcessHandle, uint DesiredAccess, out IntPtr TokenHandle);

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool GetTokenInformation(IntPtr TokenHandle, int TokenInformationClass, IntPtr TokenInformation, int TokenInformationLength, out int ReturnLength);

    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool ConvertSidToStringSid(IntPtr Sid, out IntPtr StringSid);

    [DllImport("kernel32.dll")]
    private static extern IntPtr LocalFree(IntPtr hMem);

    public static string GetProcessPackageFullName(int pid) {
        if (pid <= 0) return null;
        IntPtr hProc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
        if (hProc == IntPtr.Zero) return null;
        try {
            int len = 0;
            int rc = GetPackageFullName(hProc, ref len, null);
            if (rc != 122 || len <= 0) return null;
            var sb = new StringBuilder(len);
            rc = GetPackageFullName(hProc, ref len, sb);
            return rc == 0 ? sb.ToString() : null;
        } finally {
            CloseHandle(hProc);
        }
    }

    public static string GetProcessUserSid(int pid) {
        if (pid <= 0) return null;
        IntPtr hProc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid);
        if (hProc == IntPtr.Zero) return null;
        IntPtr hToken = IntPtr.Zero;
        IntPtr buf = IntPtr.Zero;
        IntPtr pSidStr = IntPtr.Zero;
        try {
            if (!OpenProcessToken(hProc, TOKEN_QUERY, out hToken) || hToken == IntPtr.Zero) return null;
            int needed = 0;
            GetTokenInformation(hToken, TokenUser, IntPtr.Zero, 0, out needed);
            if (needed <= 0) return null;
            buf = Marshal.AllocHGlobal(needed);
            if (!GetTokenInformation(hToken, TokenUser, buf, needed, out needed)) return null;
            var tu = (TOKEN_USER)Marshal.PtrToStructure(buf, typeof(TOKEN_USER));
            if (tu.User.Sid == IntPtr.Zero) return null;
            if (!ConvertSidToStringSid(tu.User.Sid, out pSidStr) || pSidStr == IntPtr.Zero) return null;
            return Marshal.PtrToStringUni(pSidStr);
        } finally {
            if (pSidStr != IntPtr.Zero) LocalFree(pSidStr);
            if (buf != IntPtr.Zero) Marshal.FreeHGlobal(buf);
            if (hToken != IntPtr.Zero) CloseHandle(hToken);
            CloseHandle(hProc);
        }
    }

    public static int ActivatePackagedApp(string aumid, out uint processId) {
        processId = 0;
        var clsid = new Guid("45BA127D-10A8-46EA-8AB7-56EA9078943C");
        Type comType = Type.GetTypeFromCLSID(clsid, false);
        if (comType == null) return unchecked((int)0x80040154);
        object obj = Activator.CreateInstance(comType);
        try {
            var mgr = (IApplicationActivationManager)obj;
            return mgr.ActivateApplication(aumid, null, ActivateOptions.None, out processId);
        } finally {
            if (obj != null && Marshal.IsComObject(obj)) {
                Marshal.FinalReleaseComObject(obj);
            }
        }
    }
}
'@

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$tempBase = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$workRoot = Join-Path $tempBase ('medscale-msix-qual-' + [guid]::NewGuid().ToString('N').Substring(0, 8))

$cleanExpectedSha = if ($ExpectedPortableZipSha256) { $ExpectedPortableZipSha256.Trim().ToLowerInvariant() } else { '' }
if ($cleanExpectedSha -notmatch '^[0-9a-f]{64}$') {
    throw 'ExpectedPortableZipSha256 must be a 64-character hexadecimal SHA-256 digest'
}

$layoutVersion = Resolve-MsixLayoutVersion -Version $Version -MsixQuadVersion $MsixQuadVersion
$testSubject = 'CN=MedScaleEphemeralRunnerTest'
$testMsix = ''
$cert = $null
$installedPkgName = $null
$expectedPkgFullName = $null
$expectedUserSid = [System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$trackedRootPids = [System.Collections.Generic.HashSet[int]]::new()

$report = [ordered]@{
    schema                       = 'medscale.msix-package-identity-qualification.v1'
    release_tag                  = $ReleaseTag
    msix_version                 = $null
    portable_zip_source          = $null
    portable_zip_name            = $null
    portable_zip_sha256          = $null
    medscale_exe_sha256          = $null
    unsigned_msix_name           = $null
    unsigned_msix_bytes          = 0
    unsigned_msix_sha256         = $null
    store_published              = $false
    production_trust_claimed     = $false
    install_status               = 'NOT_RUN'
    launch_status                = 'NOT_RUN'
    launch_method                = $null
    package_family_name          = $null
    package_full_name            = $null
    observed_package_full_name   = $null
    package_identity_verified    = $false
    expected_user_sid            = $expectedUserSid
    observed_user_sid            = $null
    process_owner_verified       = $false
    webview2_process_seen        = $false
    webview2_tree_pid_count      = 0
    network_polls_completed      = 0
    network_observation_verified = $false
    remote_tcp_connections       = 0
    observed_remote_endpoints    = @()
    vfs_local_cache_exists       = $false
    uninstall_verified           = $false
    cert_cleaned_up              = $false
    msix_deleted                 = $false
    work_root_deleted            = $false
}

function Find-PackagedMedScaleRootPids {
    param([string]$TargetPackageFullName)
    $rawProcs = @(Get-Process -Name 'MedScale' -ErrorAction SilentlyContinue)
    $candidatePids = ConvertTo-ProcessIdArray $rawProcs
    $matched = [System.Collections.Generic.List[int]]::new()
    if (-not [string]::IsNullOrWhiteSpace($TargetPackageFullName)) {
        foreach ($candidatePid in $candidatePids) {
            if ([MsixProcNative]::GetProcessPackageFullName($candidatePid) -eq $TargetPackageFullName) {
                [void]$matched.Add($candidatePid)
            }
        }
    }
    $arr = [int[]]$matched.ToArray()
    return ,$arr
}

function Stop-PackagedAppTree {
    param(
        [string]$TargetPackageFullName,
        [int[]]$SeedRootPids = @()
    )

    $allCim = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue)
    $pkgMatched = [System.Collections.Generic.List[int]]::new()
    if (-not [string]::IsNullOrWhiteSpace($TargetPackageFullName)) {
        foreach ($row in $allCim) {
            $rowPidArr = ConvertTo-ProcessIdArray $row.ProcessId
            if ($rowPidArr.Count -eq 0) { continue }
            $rowPid = [int]$rowPidArr[0]
            if ([MsixProcNative]::GetProcessPackageFullName($rowPid) -eq $TargetPackageFullName) {
                [void]$pkgMatched.Add($rowPid)
            }
        }
    }

    $procMap = @{}
    foreach ($row in $allCim) {
        $rowPidArr = ConvertTo-ProcessIdArray $row.ProcessId
        if ($rowPidArr.Count -gt 0) {
            $procMap[[int]$rowPidArr[0]] = $row
        }
    }
    $protectedPids = [System.Collections.Generic.HashSet[int]]::new()
    [void]$protectedPids.Add([int]$PID)
    $walkPid = [int]$PID
    while ($procMap.ContainsKey($walkPid)) {
        $currRow = $procMap[$walkPid]
        $parentArr = ConvertTo-ProcessIdArray $currRow.ParentProcessId
        if ($parentArr.Count -eq 0) { break }
        $parentPid = [int]$parentArr[0]
        if ($parentPid -le 0 -or $protectedPids.Contains($parentPid)) { break }
        if ($procMap.ContainsKey($parentPid)) {
            $currTime = ConvertTo-ProcessCreationUtc $currRow
            $parentTime = ConvertTo-ProcessCreationUtc $procMap[$parentPid]
            if ($null -ne $currTime -and $null -ne $parentTime -and $parentTime -gt $currTime) {
                break
            }
        }
        [void]$protectedPids.Add($parentPid)
        $walkPid = $parentPid
    }

    $roots = ConvertTo-ProcessIdArray $SeedRootPids ([int[]]$pkgMatched.ToArray())
    if ($roots.Count -eq 0) { return }

    $tree = Get-ProcessTreeSnapshot -AllProcessRows $allCim -RootPids $roots
    foreach ($targetPid in $tree.TerminationOrder) {
        if ($protectedPids.Contains($targetPid)) { continue }
        Stop-Process -Id $targetPid -Force -ErrorAction SilentlyContinue
    }

    for ($waitIdx = 0; $waitIdx -lt 10; $waitIdx++) {
        $remaining = Find-PackagedMedScaleRootPids -TargetPackageFullName $TargetPackageFullName
        if ($remaining.Count -eq 0) { break }
        Start-Sleep -Milliseconds 500
    }
}

try {
    New-Item -ItemType Directory -Force -Path $workRoot | Out-Null
    $zipAsset = Resolve-MsixPortableZipAsset -ReleaseTag $ReleaseTag -Version $Version -LocalPortableZipPath $LocalPortableZipPath -DownloadDir $workRoot
    $zipPath = $zipAsset.Path
    if ($zipAsset.Mode -eq 'local') {
        Write-Output "Using local portable zip $zipPath ..."
    } else {
        Write-Output "Downloading $($zipAsset.Url) ..."
        Invoke-WebRequest -Uri $zipAsset.Url -OutFile $zipPath -UseBasicParsing
    }
    $actualZipSha = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualZipSha -ne $cleanExpectedSha) {
        throw "Portable zip SHA-256 mismatch: $actualZipSha != $cleanExpectedSha"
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
        --version $layoutVersion `
        --arch x64 `
        --pack
    if ($LASTEXITCODE -ne 0) { throw 'prepare_msix_layout.py unsigned --pack failed' }

    $unsignedResolved = Resolve-MsixPackageFromReceipt -StageDir $unsignedStage
    if ([string]$unsignedResolved.Receipt.executable_sha256 -ne $exeSha) {
        throw "Unsigned MSIX receipt executable_sha256 mismatch: $($unsignedResolved.Receipt.executable_sha256) != $exeSha"
    }
    $unsignedMsix = $unsignedResolved.MsixPath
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
    python (Join-Path $repoRoot 'scripts\prepare_msix_layout.py') `
        --exe $exeItem.FullName `
        --out-dir $testStage `
        --version $layoutVersion `
        --arch x64 `
        --publisher $testSubject `
        --pack
    if ($LASTEXITCODE -ne 0) { throw 'prepare_msix_layout.py ephemeral --pack failed' }

    $testResolved = Resolve-MsixPackageFromReceipt -StageDir $testStage
    if ([string]$testResolved.Receipt.executable_sha256 -ne $exeSha) {
        throw "Ephemeral MSIX receipt executable_sha256 mismatch: $($testResolved.Receipt.executable_sha256) != $exeSha"
    }
    $testMsix = $testResolved.MsixPath
    $cerPath = Join-Path $testWork 'ephemeral.cer'

    $report.msix_version = $unsignedResolved.MsixVersion
    $report.portable_zip_source = $zipAsset.Mode
    $report.portable_zip_name = $zipAsset.AssetName
    $report.portable_zip_sha256 = $actualZipSha
    $report.medscale_exe_sha256 = $exeSha
    $report.unsigned_msix_name = (Split-Path -Leaf $unsignedMsix)
    $report.unsigned_msix_bytes = $unsignedMsixBytes
    $report.unsigned_msix_sha256 = $unsignedMsixSha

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
    if ($pkg) { $installedPkgName = $pkg.PackageFullName }
    if (-not $pkg -or $pkg.Status -ne 'Ok') { throw "Installed MSIX package status invalid: $($pkg.Status)" }
    $expectedPkgFullName = $pkg.PackageFullName
    $report.install_status = 'PASS'
    $report.package_family_name = $pkg.PackageFamilyName
    $report.package_full_name = $expectedPkgFullName

    # Launch via packaged shell AUMID / COM ApplicationActivationManager / Invoke-CommandInDesktopPackage.
    $aumid = "$($pkg.PackageFamilyName)!MedScaleDesktop"
    $rootPids = [int[]]@()

    try {
        [uint32]$activatedPid = 0
        $hr = [MsixProcNative]::ActivatePackagedApp($aumid, [ref]$activatedPid)
        if ($hr -eq 0) {
            $report.launch_method = 'application_activation_manager'
            for ($poll = 0; $poll -lt 8; $poll++) {
                Start-Sleep -Milliseconds 500
                $rootPids = Find-PackagedMedScaleRootPids -TargetPackageFullName $expectedPkgFullName
                if ($rootPids.Count -gt 0) { break }
            }
        }
    } catch {
        Write-Warning "ApplicationActivationManager activation failed: $($_.Exception.Message)"
    }

    if ($rootPids.Count -eq 0) {
        try {
            Start-Process "shell:AppsFolder\$aumid"
            $report.launch_method = 'shell_appsfolder'
            for ($poll = 0; $poll -lt 10; $poll++) {
                Start-Sleep -Milliseconds 500
                $rootPids = Find-PackagedMedScaleRootPids -TargetPackageFullName $expectedPkgFullName
                if ($rootPids.Count -gt 0) { break }
            }
        } catch {
            Write-Warning "shell:AppsFolder launch failed: $($_.Exception.Message)"
        }
    }

    if ($rootPids.Count -eq 0) {
        try {
            $exeInPkg = Join-Path $pkg.InstallLocation 'MedScale.exe'
            Invoke-CommandInDesktopPackage -PackageFamilyName $pkg.PackageFamilyName -AppId 'MedScaleDesktop' -Command $exeInPkg -PreventBreakaway
            $report.launch_method = 'invoke_command_in_desktop_package'
            for ($poll = 0; $poll -lt 12; $poll++) {
                Start-Sleep -Milliseconds 500
                $rootPids = Find-PackagedMedScaleRootPids -TargetPackageFullName $expectedPkgFullName
                if ($rootPids.Count -gt 0) { break }
            }
        } catch {
            Write-Warning "Invoke-CommandInDesktopPackage fallback failed: $($_.Exception.Message)"
        }
    }

    # Observe live packaged process tree, package identity, owner SID, WebView2 children, and TCP sockets.
    $seenWebView2Pids = [System.Collections.Generic.HashSet[int]]::new()
    $observedRemoteEndpoints = [System.Collections.Generic.HashSet[string]]::new()
    $identityOkAcrossPolls = ($rootPids.Count -gt 0)
    $ownerOkAcrossPolls = ($rootPids.Count -gt 0)
    $networkPollsCompleted = 0

    for ($obsIdx = 0; $obsIdx -lt 8; $obsIdx++) {
        $liveRoots = Find-PackagedMedScaleRootPids -TargetPackageFullName $expectedPkgFullName
        if ($liveRoots.Count -eq 0) {
            $identityOkAcrossPolls = $false
            break
        }
        foreach ($rPid in $liveRoots) {
            [void]$trackedRootPids.Add($rPid)
            $obsPkg = [MsixProcNative]::GetProcessPackageFullName($rPid)
            if ($null -eq $report.observed_package_full_name -and $obsPkg) {
                $report.observed_package_full_name = $obsPkg
            }
            if ($obsPkg -ne $expectedPkgFullName) {
                $identityOkAcrossPolls = $false
            }
            $obsSid = [MsixProcNative]::GetProcessUserSid($rPid)
            if ($null -eq $report.observed_user_sid -and $obsSid) {
                $report.observed_user_sid = $obsSid
            }
            if ([string]::IsNullOrWhiteSpace($obsSid) -or $obsSid -ne $expectedUserSid) {
                $ownerOkAcrossPolls = $false
            }
        }

        $allCim = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue)
        $tree = Get-ProcessTreeSnapshot -AllProcessRows $allCim -RootPids $liveRoots
        foreach ($wvPid in $tree.WebView2TreePids) {
            [void]$seenWebView2Pids.Add($wvPid)
            $wvSid = [MsixProcNative]::GetProcessUserSid($wvPid)
            if ($wvSid -and $wvSid -ne $expectedUserSid) {
                $ownerOkAcrossPolls = $false
            }
        }

        $conns = @(Get-NetTCPConnection -State Established, SynSent -ErrorAction SilentlyContinue)
        $remoteConns = Select-PackageScopedRemoteTcpConnections -Connections $conns -ScopedPids $tree.AllTreePids
        foreach ($rc in $remoteConns) {
            [void]$observedRemoteEndpoints.Add("pid:$($rc.OwningProcess)->$($rc.RemoteAddress):$($rc.RemotePort)")
        }
        $networkPollsCompleted += 1
        Start-Sleep -Seconds 1
    }

    $finalRoots = Find-PackagedMedScaleRootPids -TargetPackageFullName $expectedPkgFullName
    $aliveAtEnd = ($finalRoots.Count -gt 0)

    $report.package_identity_verified = ($aliveAtEnd -and $identityOkAcrossPolls -and ($report.observed_package_full_name -eq $expectedPkgFullName))
    $report.process_owner_verified = ($aliveAtEnd -and $ownerOkAcrossPolls -and ($report.observed_user_sid -eq $expectedUserSid))
    $report.webview2_process_seen = ($seenWebView2Pids.Count -gt 0)
    $report.webview2_tree_pid_count = $seenWebView2Pids.Count
    $report.network_polls_completed = $networkPollsCompleted
    $report.network_observation_verified = ($networkPollsCompleted -ge 3)
    $report.remote_tcp_connections = $observedRemoteEndpoints.Count
    $report.observed_remote_endpoints = @($observedRemoteEndpoints)
    $report.launch_status = if (
        $aliveAtEnd -and
        $report.package_identity_verified -and
        $report.process_owner_verified -and
        $report.webview2_process_seen -and
        $report.network_observation_verified -and
        ($report.remote_tcp_connections -eq 0)
    ) { 'PASS' } else { 'FAIL' }

    $pkgCache = Join-Path $env:LOCALAPPDATA "Packages\$($pkg.PackageFamilyName)\LocalCache"
    $report.vfs_local_cache_exists = (Test-Path -LiteralPath $pkgCache)

    Stop-PackagedAppTree -TargetPackageFullName $expectedPkgFullName -SeedRootPids @($trackedRootPids)

    for ($attempt = 1; $attempt -le 3; $attempt++) {
        try {
            Remove-AppxPackage -Package $installedPkgName -ErrorAction Stop
            break
        } catch {
            if ($attempt -eq 3) { throw }
            Stop-PackagedAppTree -TargetPackageFullName $expectedPkgFullName -SeedRootPids @($trackedRootPids)
            Start-Sleep -Seconds 2
        }
    }
    $installedPkgName = $null
    $after = Get-AppxPackage -Name 'MedScale.Desktop.Preview'
    $leftoverProcs = Find-PackagedMedScaleRootPids -TargetPackageFullName $expectedPkgFullName
    if ($after -or $leftoverProcs.Count -gt 0) {
        throw 'MSIX package or packaged process still present after Remove-AppxPackage'
    }
    $report.uninstall_verified = $true
} finally {
    Stop-PackagedAppTree -TargetPackageFullName $expectedPkgFullName -SeedRootPids @($trackedRootPids)
    if ($installedPkgName) {
        Remove-AppxPackage -Package $installedPkgName -ErrorAction SilentlyContinue
    }
    if ($cert) {
        $thumb = $cert.Thumbprint
        $stores = @('Cert:\CurrentUser\My', 'Cert:\LocalMachine\Root', 'Cert:\LocalMachine\TrustedPeople')
        foreach ($store in $stores) {
            Get-ChildItem $store -ErrorAction SilentlyContinue |
                Where-Object { $_.Thumbprint -eq $thumb -or $_.Subject -eq $testSubject } |
                Remove-Item -Force -ErrorAction SilentlyContinue
        }
        $remainingCerts = @()
        foreach ($store in $stores) {
            $remainingCerts += @(Get-ChildItem $store -ErrorAction SilentlyContinue |
                Where-Object { $_.Thumbprint -eq $thumb -or $_.Subject -eq $testSubject })
        }
        $report.cert_cleaned_up = ($remainingCerts.Count -eq 0)
    }
    if ($testMsix -and (Test-Path -LiteralPath $testMsix)) {
        Remove-Item -LiteralPath $testMsix -Force -ErrorAction SilentlyContinue
    }
    $report.msix_deleted = (-not $testMsix) -or (-not (Test-Path -LiteralPath $testMsix))
    Remove-Item -LiteralPath $workRoot -Recurse -Force -ErrorAction SilentlyContinue
    $report.work_root_deleted = -not (Test-Path -LiteralPath $workRoot)
}

$jsonText = $report | ConvertTo-Json -Depth 6
if ($OutReport) {
    $parentDir = Split-Path -Parent $OutReport
    if ($parentDir) { New-Item -ItemType Directory -Force -Path $parentDir | Out-Null }
    $jsonText | Set-Content -LiteralPath $OutReport -Encoding UTF8
}
Write-Output $jsonText

$verdict = Test-MsixQualificationAcceptance -Report $report
if (-not $verdict.Passed) {
    throw "MSIX qualification failed: $($verdict.Failures -join '; ')"
}
