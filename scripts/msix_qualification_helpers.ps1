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
        if ($childrenByParent.ContainsKey($curr)) {
            foreach ($childPid in $childrenByParent[$curr]) {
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
        if ($stateText -notin @('Established', 'SynSent', '5', '2')) { continue }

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
