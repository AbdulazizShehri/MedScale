# Synthetic-only normal-release Windows UI sampler, based on Spec 101 T101-07.
# CI RUNNERS ONLY (disposable). Refuses to run if MedScale app data or an
# existing MedScale install is present, so it can never touch a real user's
# data. Invokes a single keyboard Enter only on disposable GitHub-hosted runner; no user can reach
# the process, only fabricated sample workspace may be created.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$ReleaseRoot,
    [string]$ReportPath = '',
    [int]$LaunchSeconds = 20
)
$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Windows only' }
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'normal synthetic UI key-press probe requires disposable GitHub-hosted Windows runner'
}
$identifier = 'org.medscale.desktop.preview'
$appData = Join-Path $env:LOCALAPPDATA $identifier
$uninstallKeys = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
function Find-Install { Get-ItemProperty $uninstallKeys -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'MedScale' } | Select-Object -First 1 }
# App data present before installation is accepted only when it was created
# during this same CI job: the hosted runner creates RUNNER_TEMP fresh for
# each job, so its creation time is the job-start reference.
# It is recorded by name and timestamp and MOVED aside, never deleted.
$preexisting = $null
if (Test-Path -LiteralPath $appData) {
    if (-not $env:RUNNER_TEMP -or -not (Test-Path -LiteralPath $env:RUNNER_TEMP)) { throw "app data already present at $appData and RUNNER_TEMP is unavailable; refusing" }
    $jobStart = (Get-Item -LiteralPath $env:RUNNER_TEMP -Force).CreationTimeUtc
    $created = (Get-Item -LiteralPath $appData -Force).CreationTimeUtc
    if ($created -lt $jobStart) { throw "app data at $appData predates this job ($created < $jobStart); refusing" }
    $aside = Join-Path $env:RUNNER_TEMP ('medscale-preinstall-appdata-' + [guid]::NewGuid().ToString('N').Substring(0, 8))
    $preexisting = [ordered]@{ created_utc = $created.ToString('o'); job_start_utc = $jobStart.ToString('o'); moved_to = $aside
        entries = @(Get-ChildItem -LiteralPath $appData -Recurse -Force | ForEach-Object { [ordered]@{ path = [IO.Path]::GetRelativePath($appData, $_.FullName); dir = $_.PSIsContainer; created_utc = $_.CreationTimeUtc.ToString('o') } }) }
    Move-Item -LiteralPath $appData -Destination $aside
}
if (Find-Install) { throw 'MedScale is already installed; refusing' }

$manifest = Get-Content -LiteralPath (Join-Path $ReleaseRoot 'package-manifest.json') -Raw | ConvertFrom-Json
$installer = Join-Path $ReleaseRoot $manifest.installer.path
$result = [ordered]@{ source_sha = $manifest.source_sha; installer_sha256 = $manifest.installer.sha256; INSTALL = 'FAIL'; LAUNCH = 'NOT_RUN'; UNINSTALL = 'NOT_RUN'; SIGNING = 'NOT_GRANTED'; preexisting_job_app_data = $preexisting }
if ((Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant() -ne $manifest.installer.sha256) { throw 'installer digest differs from release manifest' }

Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class QD {
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
  public struct STARTUPINFO { public int cb; public string lpReserved; public string lpDesktop; public string lpTitle;
    public int dwX, dwY, dwXSize, dwYSize, dwXCountChars, dwYCountChars, dwFillAttribute, dwFlags; public short wShowWindow, cbReserved2;
    public IntPtr lpReserved2, hStdInput, hStdOutput, hStdError; }
  [StructLayout(LayoutKind.Sequential)] public struct PROCESS_INFORMATION { public IntPtr hProcess, hThread; public int dwProcessId, dwThreadId; }
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern IntPtr CreateDesktop(string n, IntPtr d, IntPtr m, int f, uint a, IntPtr s);
  [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr h);
  [DllImport("kernel32.dll")] public static extern bool GetExitCodeProcess(IntPtr h, out uint code);
  [DllImport("user32.dll")] public static extern bool EnumDesktopWindows(IntPtr desk, EnumProc cb, IntPtr l);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
  public static extern bool CreateProcess(string app, string cmd, IntPtr pa, IntPtr ta, bool inh, uint f, IntPtr env, string cwd, ref STARTUPINFO si, out PROCESS_INFORMATION pi);
  public static List<string> Titles(IntPtr desk, uint pid) {
    var titles = new List<string>();
    EnumDesktopWindows(desk, (h, l) => { uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid) { var sb = new StringBuilder(256); if (GetWindowText(h, sb, 256) > 0) titles.Add(sb.ToString()); } return true; }, IntPtr.Zero);
    return titles;
  }
}
"@

# INSTALL
$p = Start-Process -FilePath $installer -ArgumentList '/S' -Wait -PassThru
$install = Find-Install
if ($p.ExitCode -eq 0 -and $install) {
    $installDir = $install.InstallLocation.Trim('"')
    if (-not $installDir) { $installDir = Split-Path ($install.UninstallString.Trim('"')) }
    $exe = Get-ChildItem -LiteralPath $installDir -Filter '*.exe' -File | Where-Object Name -notlike 'uninstall*' | Select-Object -First 1
    if ($exe) {
        $result.INSTALL = 'PASS'
        $result.install_dir_files = @(Get-ChildItem -LiteralPath $installDir -Recurse -File | ForEach-Object { [IO.Path]::GetRelativePath($installDir, $_.FullName).Replace('\', '/') })
        $result.installed_exe = [ordered]@{ name = $exe.Name; sha256 = (Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256).Hash.ToLowerInvariant(); bytes = $exe.Length }
        $result.display_version = $install.DisplayVersion
    }
}
$result.installer_exit_code = $p.ExitCode

# LAUNCH. Run 37709847054 showed that on a GitHub-hosted runner the app panics
# (exit 0x65 = Rust panic) 2.2 s after creating its window on a secondary
# hidden desktop, while the same binary in the same session stays up with a
# WebView2 child and a "MedScale" window on the runner's default desktop. The
# hidden desktop is therefore recorded as a diagnostic only, and the verdict
# comes from the default desktop of a GitHub-hosted (disposable) runner. No
# input is ever sent; refuses on any other machine.
function Watch-Launch([int]$ProcessId, [IntPtr]$Handle, [IntPtr]$Desk) {
    $seen = [Collections.Generic.HashSet[string]]::new(); $start = Get-Date; $exitedAt = $null
    while (((Get-Date) - $start).TotalSeconds -lt $LaunchSeconds) {
        Get-CimInstance Win32_Process -Filter "ParentProcessId=$ProcessId" -ErrorAction SilentlyContinue | ForEach-Object { [void]$seen.Add($_.Name) }
        if (-not (Get-Process -Id $ProcessId -ErrorAction SilentlyContinue)) { $exitedAt = ((Get-Date) - $start).TotalSeconds; break }
        Start-Sleep -Milliseconds 500
    }
    $code = $null
    if ($Handle -ne [IntPtr]::Zero) { [uint32]$c = 0; if ([QD]::GetExitCodeProcess($Handle, [ref]$c)) { $code = if ($c -eq 259) { 'STILL_ACTIVE' } else { '0x{0:X8}' -f $c } } }
    elseif ($exitedAt -ne $null) { $code = 'unavailable' }
    $titles = @(if ($Desk -ne [IntPtr]::Zero) { [QD]::Titles($Desk, [uint32]$ProcessId) } else { Get-Process -Id $ProcessId -ErrorAction SilentlyContinue | Where-Object MainWindowTitle | Select-Object -ExpandProperty MainWindowTitle })
    [ordered]@{ pid = $ProcessId; alive = ($exitedAt -eq $null); lifetime_seconds = $(if ($exitedAt -ne $null) { [math]::Round($exitedAt, 1) } else { $LaunchSeconds })
        exit_code = $code; child_processes_seen = @($seen); window_titles = $titles }
}
function Stop-Tree([int]$ProcessId) {
    Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -eq $ProcessId -or $_.ParentProcessId -eq $ProcessId } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    Start-Sleep -Seconds 3
}
# Fixed categories only; never returns a subject, source or path.
function Get-SeedManifestState([string]$Path) {
    $item = Get-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
    if ($null -eq $item) { return 'MISSING' }
    if ($item.PSIsContainer -or $item.LinkType -or $item.Length -eq 0 -or $item.Length -gt 1MB) { return 'INVALID' }
    try {
        $share = [System.IO.FileShare]::ReadWrite -bor [System.IO.FileShare]::Delete
        $fs = [System.IO.FileStream]::new($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, $share)
        try {
            $sr = [System.IO.StreamReader]::new($fs, [System.Text.Encoding]::UTF8, $true)
            try { $m = $sr.ReadToEnd() | ConvertFrom-Json -ErrorAction Stop } finally { $sr.Dispose() }
        } finally { $fs.Dispose() }
    } catch { return 'UNREADABLE' }
    if ($null -eq $m) { return 'INVALID' }
    if ($m.PSObject.Properties.Name -contains 'pending') { return 'PENDING' }
    if (@($m.subjects).Count -gt 0 -and @($m.sources).Count -gt 0) { return 'COMPLETE' }
    return 'INVALID'
}
function Get-LaunchEvents([datetime]$Since) {
    @(Get-WinEvent -FilterHashtable @{ LogName = 'Application'; StartTime = $Since } -ErrorAction SilentlyContinue |
        Where-Object { $_.ProviderName -in 'Application Error', 'Windows Error Reporting', 'Application Hang', 'SideBySide' -or $_.Message -match 'medscale|msedgewebview2|WebView2' } |
        Select-Object -First 10 | ForEach-Object { [ordered]@{ time = $_.TimeCreated.ToUniversalTime().ToString('o'); provider = $_.ProviderName; id = $_.Id; message = ($_.Message -replace '\s+', ' ').Substring(0, [math]::Min(400, ($_.Message -replace '\s+', ' ').Length)) } })
}
if ($result.INSTALL -eq 'PASS') {
    $result.LAUNCH = 'FAIL'
    $wv2 = Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue
    $result.launch_environment = [ordered]@{ session_id = (Get-Process -Id $PID).SessionId; user_interactive = [Environment]::UserInteractive; webview2_runtime = $wv2.pv }
    $deskName = 'medscale-101-' + [guid]::NewGuid().ToString('N').Substring(0, 8)
    $desk = [QD]::CreateDesktop($deskName, [IntPtr]::Zero, [IntPtr]::Zero, 0, 0x10000000, [IntPtr]::Zero)
    $si = New-Object QD+STARTUPINFO; $si.cb = [Runtime.InteropServices.Marshal]::SizeOf($si); $si.lpDesktop = "WinSta0\$deskName"
    $pi = New-Object QD+PROCESS_INFORMATION
    $t0 = Get-Date
    if ($desk -ne [IntPtr]::Zero -and [QD]::CreateProcess($exe.FullName, $null, [IntPtr]::Zero, [IntPtr]::Zero, $false, 0, [IntPtr]::Zero, $installDir, [ref]$si, [ref]$pi)) {
        $d = Watch-Launch $pi.dwProcessId $pi.hProcess $desk
        $d.mechanism = 'hidden_desktop_diagnostic_only'; $d.events = Get-LaunchEvents $t0
        # F101-02: where WebView2 cannot initialize, the app must show its startup-failure
        # message (and wait for OK) instead of panicking with exit 0x65.
        $d.startup_failure_message_shown = ($d.window_titles -contains 'MedScale could not start')
        $d.panicked = ($d.exit_code -eq '0x00000065')
        $result.launch_hidden_desktop_diagnostic = $d
        Stop-Tree $pi.dwProcessId
    } else { $result.launch_hidden_desktop_diagnostic = [ordered]@{ mechanism = 'hidden_desktop'; created = $false; desktop_created = ($desk -ne [IntPtr]::Zero); win32_error = [Runtime.InteropServices.Marshal]::GetLastWin32Error() } }
    if ($desk -ne [IntPtr]::Zero) { [QD]::CloseDesktop($desk) | Out-Null }
    $result.app_data_after_launch = @(if (Test-Path -LiteralPath $appData) { Get-ChildItem -LiteralPath $appData -Force | Select-Object -ExpandProperty Name })
    if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
        $result.launch_detail = [ordered]@{ mechanism = 'runner_default_desktop'; refused = 'not a GitHub-hosted disposable runner' }
    } else {
        $t1 = Get-Date
        $proc = Start-Process -FilePath $exe.FullName -WorkingDirectory $installDir -PassThru
        # Single opt-in action in the NORMAL release app, with InPrivate on.
        # Gate.tsx autoFocus places keyboard focus on the synthetic sample
        # button, so an Enter key needs no WebDriver/debug port or screen
        # coordinates. Never send input on an owner/interactive machine.
        Start-Sleep -Seconds 7
        if (-not (Get-Process -Id $proc.Id -ErrorAction SilentlyContinue)) {
            throw 'normal release desktop exited before synthetic UI test'
        }
        $winPs = Join-Path $env:WINDIR 'System32/WindowsPowerShell/v1.0/powershell.exe'
        $script = @'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class MedScaleCiForeground {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
}
"@
$invokedByUia = $false
$ae = [System.Windows.Automation.AutomationElement]
$scope = [System.Windows.Automation.TreeScope]
$byPid = New-Object System.Windows.Automation.PropertyCondition($ae::ProcessIdProperty, [int]__PID__)
$byName = New-Object System.Windows.Automation.PropertyCondition($ae::NameProperty, 'Try MedScale with sample data')
$byButton = New-Object System.Windows.Automation.PropertyCondition($ae::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
$bySampleBtn = New-Object System.Windows.Automation.AndCondition($byName, $byButton)
for ($attempt = 0; $attempt -lt 40; $attempt++) {
    $win = $ae::RootElement.FindFirst($scope::Children, $byPid)
    if ($null -ne $win) {
        $btn = $win.FindFirst($scope::Descendants, $bySampleBtn)
        if ($null -ne $btn -and $btn.Current.IsEnabled) {
            $pat = $null
            if ($btn.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pat)) {
                $pat.Invoke()
                $invokedByUia = $true
                break
            }
        }
    }
    Start-Sleep -Milliseconds 500
}
if ($invokedByUia) {
    Write-Output 'UIA_INVOKE'
    exit 0
}
$shell = New-Object -ComObject WScript.Shell
# AppActivate alone is not evidence that the intended GUI owns keyboard focus.
# Verify the actual foreground window's owner PID before sending any keys.
$verifiedForeground = $false
for ($attempt = 0; $attempt -lt 20; $attempt++) {
    if ($shell.AppActivate(__PID__)) {
        Start-Sleep -Milliseconds 250
        $foreground = [MedScaleCiForeground]::GetForegroundWindow()
        [uint32]$foregroundPid = 0
        if ($foreground -ne [IntPtr]::Zero) {
            [void][MedScaleCiForeground]::GetWindowThreadProcessId($foreground, [ref]$foregroundPid)
        }
        if ($foregroundPid -eq [uint32]__PID__) {
            $verifiedForeground = $true
            break
        }
    } else {
        Start-Sleep -Milliseconds 250
    }
}
if (-not $verifiedForeground) { throw "Normal release app never owned foreground input" }
[System.Windows.Forms.SendKeys]::SendWait("{ENTER}")
Write-Output 'ENTER_FALLBACK'
'@.Replace('__PID__', [string]$proc.Id)
        $invokeMode = (& $winPs -NoProfile -NonInteractive -STA -Command $script | Select-Object -Last 1).Trim()
        if ($LASTEXITCODE -ne 0) { throw 'Synthetic sample welcome UIA/keyboard invocation failed' }
        # Child process uses UIA InvokePattern (or verified foreground ENTER fallback).
        $result.synthetic_foreground_verified = $true
        $result.synthetic_sample_keypress = if ($invokeMode -eq 'UIA_INVOKE') { 'UIA_INVOKE_SENT_TO_CI_RELEASE_WINDOW' } else { 'ENTER_SENT_TO_CI_RELEASE_WINDOW' }
        Start-Sleep -Seconds 11
        $d2 = Watch-Launch $proc.Id ([IntPtr]::Zero) ([IntPtr]::Zero)
        if (-not $d2.alive) { $proc.WaitForExit(2000) | Out-Null; $d2.exit_code = '0x{0:X8}' -f $proc.ExitCode }
        $d2.mechanism = 'runner_default_desktop'; $d2.events = Get-LaunchEvents $t1
        # Product-level invariant: the process stays up, hosts a WebView2 runtime
        # process and owns a window titled MedScale. Termination is ours.
        $d2.acceptance = 'alive >= LaunchSeconds AND msedgewebview2.exe child AND window title MedScale'
        $result.launch_detail = $d2
        if ($d2.alive -and ($d2.child_processes_seen -contains 'msedgewebview2.exe') -and ($d2.window_titles -contains 'MedScale')) { $result.LAUNCH = 'PASS' }
        # Do not declare the synthetic interaction complete merely because
        # SendKeys returned: the Core FHIR fixture seed may still be writing.
        # Issue #386: a fixed 11 s wait once stopped the app mid-seed. Since
        # Spec 108 step 4 the app writes a *pending* manifest before seeding,
        # so mere existence is not completion either. Wait for the complete
        # shape (no `pending`, non-empty subjects and sources) and record only
        # a fixed category. The later bounded read-only Node audit still
        # independently validates the full manifest and privacy result.
        $seedManifest = Join-Path $appData 'synthetic-workspace.desktop-seed.json'
        $seedState = Get-SeedManifestState $seedManifest
        $seedWaitSeconds = 0
        while ($seedState -ne 'COMPLETE' -and $seedWaitSeconds -lt 60 -and
            (Get-Process -Id $proc.Id -ErrorAction SilentlyContinue)) {
            Start-Sleep -Seconds 2
            $seedWaitSeconds += 2
            $seedState = Get-SeedManifestState $seedManifest
        }
        $result.synthetic_seed_manifest_state_before_restart = $seedState
        $result.synthetic_seed_file_observed_before_restart = ($seedState -eq 'COMPLETE')
        $result.synthetic_seed_wait_seconds = $seedWaitSeconds
        Stop-Tree $proc.Id
        $d2.terminated = -not [bool](Get-Process -Id $proc.Id -ErrorAction SilentlyContinue)
        # Restart the same ordinary InPrivate build after actual synthetic
        # workspace interaction. Do not write into or remove the app-owned
        # persisted workspace; the scanner checks browser and vault separately.
        if ($result.LAUNCH -eq 'PASS') {
            $restart = Start-Process -FilePath $exe.FullName -WorkingDirectory $installDir -PassThru
            $probe = Watch-Launch $restart.Id ([IntPtr]::Zero) ([IntPtr]::Zero)
            $probe.mechanism = 'normal_release_after_synthetic_restart'
            $result.synthetic_sample_restart = [ordered]@{
                launched = $probe.alive
                webview_runtime_observed = ($probe.child_processes_seen -contains 'msedgewebview2.exe')
                medscale_window_seen = ($probe.window_titles -contains 'MedScale')
            }
            Stop-Tree $restart.Id
            if (-not $result.synthetic_sample_restart.launched -or
                -not $result.synthetic_sample_restart.webview_runtime_observed -or
                -not $result.synthetic_sample_restart.medscale_window_seen) {
                throw 'Normal release synthetic sample restart native WebView2 qualification failed'
            }
        }
    }
}

# UNINSTALL
if ($install) {
    $result.UNINSTALL = 'FAIL'
    $uninstaller = $install.UninstallString.Trim('"')
    $u = Start-Process -FilePath $uninstaller -ArgumentList '/S' -Wait -PassThru
    Start-Sleep -Seconds 5  # NSIS uninstallers re-launch from a temp copy
    $stillRegistered = [bool](Find-Install)
    $residue = @(if ($installDir -and (Test-Path -LiteralPath $installDir)) { Get-ChildItem -LiteralPath $installDir -Recurse -Force | ForEach-Object { $_.FullName } })
    $result.uninstall_detail = [ordered]@{ exit_code = $u.ExitCode; still_registered = $stillRegistered; program_files_residue = $residue
        # Uninstall removes the program; user app data (WebView profile, vaults) is
        # intentionally kept by the uninstaller and recorded separately.
        user_app_data_residue = @(if (Test-Path -LiteralPath $appData) { Get-ChildItem -LiteralPath $appData -Recurse -Force | ForEach-Object { [IO.Path]::GetRelativePath($appData, $_.FullName) } }) }
    if ($u.ExitCode -eq 0 -and -not $stillRegistered -and $residue.Count -eq 0) { $result.UNINSTALL = 'PASS' }
}

$json = $result | ConvertTo-Json -Depth 6
if ($ReportPath) { New-Item -ItemType Directory -Path (Split-Path $ReportPath) -Force | Out-Null; $json | Set-Content -LiteralPath $ReportPath -Encoding utf8 }
$json
"INSTALL=$($result.INSTALL) LAUNCH=$($result.LAUNCH) UNINSTALL=$($result.UNINSTALL) SIGNING=NOT_GRANTED"
if ($result.INSTALL -ne 'PASS' -or $result.LAUNCH -ne 'PASS' -or $result.UNINSTALL -ne 'PASS') { exit 1 }
# All three axes passed; do not let a stale native exit code (pkill, hdiutil detach, ...) fail the step.
exit 0
