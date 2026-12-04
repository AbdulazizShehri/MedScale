# Pure PowerShell helpers for disposable-runner MSIX package-identity qualification.
# Avoids PowerShell's array `+` scalar op_Addition trap, enforces strict process-tree
# scoping for child WebView2 helpers, filters package-scoped network connections,
# and validates all required MSIX qualification acceptance gates.

function ConvertTo-ProcessIdArray {
    [CmdletBinding()]
    param(
        [Parameter(ValueFromRemainingArguments = $true)]
        [object[]]$Sources
    )

    $seen = [System.Collections.Generic.HashSet[int]]::new()
    $ordered = [System.Collections.Generic.List[int]]::new()

    function Add-SourceItems([object]$item) {
        if ($null -eq $item) { return }
        if (
            $item -is [int] -or
            $item -is [long] -or
            $item -is [uint32] -or
            $item -is [uint64] -or
            $item -is [int16] -or
            $item -is [uint16] -or
            $item -is [string]
        ) {
            [int]$parsed = 0
            if ([int]::TryParse([string]$item, [ref]$parsed) -and $parsed -gt 0) {
                if ($seen.Add($parsed)) { [void]$ordered.Add($parsed) }
            }
            return
        }
        if ($item -is [System.Collections.IEnumerable] -and -not ($item -is [System.Collections.IDictionary])) {
            foreach ($sub in $item) {
                Add-SourceItems $sub
            }
            return
        }
        $propNames = $item.PSObject.Properties.Name
        if ($propNames -contains 'ProcessId') {
            Add-SourceItems $item.ProcessId
            return
        }
        if ($propNames -contains 'Id') {
            Add-SourceItems $item.Id
            return
        }
    }

    foreach ($src in $Sources) {
        Add-SourceItems $src
    }

    $result = [int[]]$ordered.ToArray()
    return ,$result
}

function ConvertTo-ProcessCreationUtc {
    param([AllowNull()][object]$Row)

    if ($null -eq $Row) { return $null }
    $propNames = $Row.PSObject.Properties.Name
    if (-not ($propNames -contains 'CreationDate')) { return $null }
    $raw = $Row.CreationDate
    if ($null -eq $raw) { return $null }
    if ($raw -is [DateTime]) {
        if ($raw.Kind -eq [DateTimeKind]::Unspecified) {
            return [DateTime]::SpecifyKind($raw, [DateTimeKind]::Utc)
        }
        return $raw.ToUniversalTime()
    }
    if ($raw -is [DateTimeOffset]) {
        return $raw.UtcDateTime
    }
    $rawStr = [string]$raw
    if ([string]::IsNullOrWhiteSpace($rawStr)) { return $null }
    [DateTimeOffset]$dto = [DateTimeOffset]::MinValue
    if ([DateTimeOffset]::TryParse($rawStr, [System.Globalization.CultureInfo]::InvariantCulture, [System.Globalization.DateTimeStyles]::AssumeUniversal, [ref]$dto)) {
        return $dto.UtcDateTime
    }
    return $null
}

function Get-ProcessTreeSnapshot {
    [CmdletBinding()]
    param(
        [AllowNull()][object[]]$AllProcessRows = @(),
        [AllowNull()][int[]]$RootPids = @()
    )

    $roots = ConvertTo-ProcessIdArray $RootPids
    $childrenByParent = @{}
    $rowByPid = @{}

    foreach ($row in @($AllProcessRows)) {
        if ($null -eq $row) { continue }
        $pidArr = ConvertTo-ProcessIdArray $row.ProcessId
        if ($pidArr.Count -eq 0) { continue }
        $procPid = [int]$pidArr[0]
        $parentArr = ConvertTo-ProcessIdArray $row.ParentProcessId
        $parentPid = if ($parentArr.Count -gt 0) { [int]$parentArr[0] } else { 0 }

        $rowByPid[$procPid] = $row
        if (-not $childrenByParent.ContainsKey($parentPid)) {
            $childrenByParent[$parentPid] = [System.Collections.Generic.List[int]]::new()
        }
        [void]$childrenByParent[$parentPid].Add($procPid)
    }

    $visited = [System.Collections.Generic.HashSet[int]]::new()
    $bfsLevels = [System.Collections.Generic.List[int]]::new()
    $queue = [System.Collections.Generic.Queue[int]]::new()

    foreach ($r in $roots) {
        if ($visited.Add($r)) {
            [void]$bfsLevels.Add($r)
            $queue.Enqueue($r)
        }
    }

    while ($queue.Count -gt 0) {
        $curr = $queue.Dequeue()
        $parentTime = if ($rowByPid.ContainsKey($curr)) { ConvertTo-ProcessCreationUtc $rowByPid[$curr] } else { $null }
        if ($childrenByParent.ContainsKey($curr)) {
            foreach ($childPid in $childrenByParent[$curr]) {
                $childTime = if ($rowByPid.ContainsKey($childPid)) { ConvertTo-ProcessCreationUtc $rowByPid[$childPid] } else { $null }
                if ($null -ne $parentTime -and $null -ne $childTime -and $childTime -lt $parentTime) {
                    continue
                }
                if ($visited.Add($childPid)) {
                    [void]$bfsLevels.Add($childPid)
                    $queue.Enqueue($childPid)
                }
            }
        }
    }

    $wvList = [System.Collections.Generic.List[int]]::new()
    foreach ($treePid in $bfsLevels) {
        if ($roots -contains $treePid) { continue }
        if ($rowByPid.ContainsKey($treePid)) {
            $procName = [string]$rowByPid[$treePid].Name
            if ($procName -match '^msedgewebview2(\.exe)?$') {
                [void]$wvList.Add($treePid)
            }
        }
    }

    $termOrder = [int[]]@($bfsLevels.ToArray())
    [Array]::Reverse($termOrder)

    return [pscustomobject]@{
        RootPids         = [int[]]$roots
        AllTreePids      = [int[]]$bfsLevels.ToArray()
        WebView2TreePids = [int[]]$wvList.ToArray()
        TerminationOrder = [int[]]$termOrder
    }
}

function Select-PackageScopedRemoteTcpConnections {
    [CmdletBinding()]
    param(
        [AllowNull()][object[]]$Connections = @(),
        [AllowNull()][int[]]$ScopedPids = @()
    )

    $pidSet = [System.Collections.Generic.HashSet[int]]::new()
    foreach ($p in (ConvertTo-ProcessIdArray $ScopedPids)) {
        [void]$pidSet.Add($p)
    }

    $matched = [System.Collections.Generic.List[object]]::new()
    if ($pidSet.Count -eq 0) {
        $empty = [object[]]@()
        return ,$empty
    }

    foreach ($conn in @($Connections)) {
        if ($null -eq $conn) { continue }
        $ownerArr = ConvertTo-ProcessIdArray $conn.OwningProcess
        if ($ownerArr.Count -eq 0) { continue }
        $ownerPid = [int]$ownerArr[0]
        if (-not $pidSet.Contains($ownerPid)) { continue }

        $stateText = [string]$conn.State
        if ($stateText -notin @('Established', 'SynSent', '5', '3')) { continue }

        $remoteAddr = [string]$conn.RemoteAddress
        if ([string]::IsNullOrWhiteSpace($remoteAddr)) { continue }
        if ($remoteAddr -match '^(127\.|::1$|0\.0\.0\.0$|::$)') { continue }

        [void]$matched.Add($conn)
    }

    $arr = [object[]]$matched.ToArray()
    return ,$arr
}

function Test-MsixQualificationAcceptance {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        $Report
    )

    function Read-Field([string]$name) {
        if ($Report -is [System.Collections.IDictionary]) {
            if ($Report.Contains($name)) { return $Report[$name] }
            return $null
        }
        $prop = $Report.PSObject.Properties[$name]
        if ($prop) { return $prop.Value }
        return $null
    }

    $failures = [System.Collections.Generic.List[string]]::new()
    if ([string](Read-Field 'install_status') -ne 'PASS') {
        [void]$failures.Add("install_status=$(Read-Field 'install_status')")
    }
    if ([string](Read-Field 'launch_status') -ne 'PASS') {
        [void]$failures.Add("launch_status=$(Read-Field 'launch_status')")
    }
    if (-not ([bool](Read-Field 'package_identity_verified'))) {
        [void]$failures.Add('package_identity_verified=false')
    }
    if (-not ([bool](Read-Field 'process_owner_verified'))) {
        [void]$failures.Add('process_owner_verified=false')
    }
    if (-not ([bool](Read-Field 'network_observation_verified'))) {
        [void]$failures.Add('network_observation_verified=false')
    }
    $remoteCount = Read-Field 'remote_tcp_connections'
    if ($null -eq $remoteCount -or [int]$remoteCount -ne 0) {
        [void]$failures.Add("remote_tcp_connections=$remoteCount")
    }
    if (-not ([bool](Read-Field 'uninstall_verified'))) {
        [void]$failures.Add('uninstall_verified=false')
    }
    if (-not ([bool](Read-Field 'cert_cleaned_up'))) {
        [void]$failures.Add('cert_cleaned_up=false')
    }
    if (-not ([bool](Read-Field 'msix_deleted'))) {
        [void]$failures.Add('msix_deleted=false')
    }

    return [pscustomobject]@{
        Passed   = ($failures.Count -eq 0)
        Failures = [string[]]$failures.ToArray()
    }
}

function Resolve-MsixPortableZipAsset {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$ReleaseTag,
        [Parameter(Mandatory = $true)]
        [string]$Version,
        [string]$LocalPortableZipPath = '',
        [Parameter(Mandatory = $true)]
        [string]$DownloadDir
    )

    $cleanVersion = $Version.Trim()
    if ([string]::IsNullOrWhiteSpace($cleanVersion)) {
        throw 'Version must not be empty'
    }

    if (-not [string]::IsNullOrWhiteSpace($LocalPortableZipPath)) {
        if (-not (Test-Path -LiteralPath $LocalPortableZipPath -PathType Leaf)) {
            throw "Local portable zip not found at '$LocalPortableZipPath'"
        }
        $localItem = Get-Item -LiteralPath $LocalPortableZipPath
        if ($localItem.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
            throw "Refusing symlink/reparse point for LocalPortableZipPath: '$LocalPortableZipPath'"
        }
        $resolvedLocal = (Resolve-Path -LiteralPath $LocalPortableZipPath).Path
        $baseSemver = ($cleanVersion -replace '[-+].*$', '')
        return [pscustomobject]@{
            Mode       = 'local'
            Path       = $resolvedLocal
            Url        = $null
            AssetName  = (Split-Path -Leaf $resolvedLocal)
            BaseSemver = $baseSemver
        }
    }

    $baseSemver = ($cleanVersion -replace '[-+].*$', '')
    if ($baseSemver -notmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$') {
        throw "Unsupported Version for portable zip asset naming: '$Version'"
    }
    $assetName = "MedScale_${baseSemver}_x64-portable.zip"

    $cleanTag = $ReleaseTag.Trim()
    if ([string]::IsNullOrWhiteSpace($cleanTag) -or $cleanTag -notmatch '^[A-Za-z0-9._-]+$') {
        throw "Invalid ReleaseTag for portable zip URL: '$ReleaseTag'"
    }
    return [pscustomobject]@{
        Mode       = 'download'
        Path       = (Join-Path $DownloadDir $assetName)
        Url        = "https://github.com/AbdulazizShehri/MedScale/releases/download/$cleanTag/$assetName"
        AssetName  = $assetName
        BaseSemver = $baseSemver
    }
}

function Resolve-MsixLayoutVersion {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$Version,
        [string]$MsixQuadVersion = ''
    )

    if (-not [string]::IsNullOrWhiteSpace($MsixQuadVersion)) {
        $cleanQuad = $MsixQuadVersion.Trim()
        if ($cleanQuad -notmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$') {
            throw "MsixQuadVersion must be a 4-part numeric quad without leading zeros (e.g. '0.1.0.1'): '$MsixQuadVersion'"
        }
        foreach ($part in ($cleanQuad -split '\.')) {
            [uint16]$parsedPart = 0
            if (-not [uint16]::TryParse($part, [ref]$parsedPart)) {
                throw "MsixQuadVersion component exceeds 65535: '$MsixQuadVersion'"
            }
        }
        return $cleanQuad
    }

    $cleanVersion = $Version.Trim()
    if ([string]::IsNullOrWhiteSpace($cleanVersion)) {
        throw 'Version must not be empty'
    }
    return $cleanVersion
}

function Resolve-MsixPackageFromReceipt {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)]
        [string]$StageDir
    )

    if (-not (Test-Path -LiteralPath $StageDir -PathType Container)) {
        throw "MSIX stage directory does not exist: '$StageDir'"
    }
    $resolvedStageDir = (Resolve-Path -LiteralPath $StageDir).Path
    $stageParent = Split-Path -Parent $resolvedStageDir
    if ([string]::IsNullOrWhiteSpace($stageParent) -or -not (Test-Path -LiteralPath $stageParent -PathType Container)) {
        throw "Invalid parent directory for MSIX stage: '$resolvedStageDir'"
    }
    $resolvedStageParent = (Resolve-Path -LiteralPath $stageParent).Path

    $receiptPath = Join-Path $resolvedStageDir 'msix-layout-receipt.json'
    if (-not (Test-Path -LiteralPath $receiptPath -PathType Leaf)) {
        $qualReceipts = @(Get-ChildItem -LiteralPath $resolvedStageDir -Filter 'qualification-receipt-*.json' -File -ErrorAction SilentlyContinue)
        if ($qualReceipts.Count -eq 0) {
            throw "No msix-layout-receipt.json or qualification-receipt-*.json found in '$resolvedStageDir'"
        }
        $selectedReceipt = $qualReceipts | Sort-Object -Property @(
            @{
                Expression = {
                    if ($_.Name -match '^qualification-receipt-(\d+)\.(\d+)\.(\d+)\.(\d+)\.json$') {
                        ('{0:D6}.{1:D6}.{2:D6}.{3:D6}' -f [int]$Matches[1], [int]$Matches[2], [int]$Matches[3], [int]$Matches[4])
                    } else {
                        '000000.000000.000000.000000'
                    }
                }
                Descending = $true
            },
            @{ Expression = { $_.LastWriteTimeUtc }; Descending = $true },
            @{ Expression = { $_.Name }; Descending = $true }
        ) | Select-Object -First 1
        $receiptPath = $selectedReceipt.FullName
    }

    $receiptItem = Get-Item -LiteralPath $receiptPath
    if ($receiptItem.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
        throw "Refusing symlink/reparse point receipt: '$receiptPath'"
    }

    $receipt = Get-Content -LiteralPath $receiptPath -Raw -Encoding UTF8 | ConvertFrom-Json
    $pkgRaw = if ($receipt.PSObject.Properties['msix_package']) { [string]$receipt.msix_package } else { '' }
    if ([string]::IsNullOrWhiteSpace($pkgRaw)) {
        $ver = if ($receipt.PSObject.Properties['version']) { [string]$receipt.version } else { '' }
        $arch = if ($receipt.PSObject.Properties['arch']) { [string]$receipt.arch } else { '' }
        if ($ver -notmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$' -or $arch -notin @('x64', 'arm64')) {
            throw "Receipt '$receiptPath' missing valid msix_package or version/arch fields"
        }
        $pkgCandidate = Join-Path $resolvedStageParent "MedScale_${ver}_${arch}.msix"
    } else {
        $trimmed = $pkgRaw.Trim()
        if ($trimmed -match '[\x00-\x1f]' -or $trimmed.Contains('..')) {
            throw "Refusing unsafe msix_package path in receipt '$receiptPath': '$pkgRaw'"
        }
        $looksRooted = [System.IO.Path]::IsPathRooted($trimmed) -and ($trimmed -match '^([A-Za-z]:[\\/]|\\\\|/)')
        if ([System.IO.Path]::IsPathRooted($trimmed) -and -not $looksRooted) {
            throw "Refusing drive-relative msix_package path in receipt '$receiptPath': '$pkgRaw'"
        }
        $pkgCandidate = if ($looksRooted) { $trimmed } else { Join-Path $resolvedStageParent $trimmed }
    }

    if ([string]::IsNullOrWhiteSpace($pkgCandidate) -or -not (Test-Path -LiteralPath $pkgCandidate -PathType Leaf)) {
        throw "Packed MSIX package missing from receipt '$receiptPath': '$pkgCandidate'"
    }
    $pkgItem = Get-Item -LiteralPath $pkgCandidate
    if ($pkgItem.Attributes -band [System.IO.FileAttributes]::ReparsePoint) {
        throw "Refusing symlink/reparse point MSIX package: '$pkgCandidate'"
    }

    $resolvedPkg = (Resolve-Path -LiteralPath $pkgCandidate).Path
    if ([System.IO.Path]::GetExtension($resolvedPkg).ToLowerInvariant() -ne '.msix') {
        throw "Resolved package must have .msix extension: '$resolvedPkg'"
    }
    $parentPrefix = $resolvedStageParent.TrimEnd('\', '/') + [System.IO.Path]::DirectorySeparatorChar
    $cmp = if ([System.IO.Path]::DirectorySeparatorChar -eq '\') { [System.StringComparison]::OrdinalIgnoreCase } else { [System.StringComparison]::Ordinal }
    if (-not $resolvedPkg.StartsWith($parentPrefix, $cmp) -and -not ($resolvedPkg -eq $resolvedStageParent)) {
        throw "Resolved MSIX package '$resolvedPkg' escapes stage parent '$resolvedStageParent'"
    }

    $msixVersion = if ($receipt.PSObject.Properties['version']) { [string]$receipt.version } else { '' }
    return [pscustomobject]@{
        MsixPath    = $resolvedPkg
        MsixVersion = $msixVersion
        ReceiptPath = (Resolve-Path -LiteralPath $receiptPath).Path
        Receipt     = $receipt
    }
}
