function ConvertTo-NativeArgument {
    param([Parameter(Mandatory = $true)][AllowEmptyString()][string]$Value)
    $escaped = $Value -replace '(\\*)"', '$1$1\"'
    $escaped = $escaped -replace '(\\+)$', '$1$1'
    return '"' + $escaped + '"'
}

function Read-BoundedText {
    param([Parameter(Mandatory = $true)][string]$Path)
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { return '' }
    $stream = [System.IO.File]::OpenRead($Path)
    try {
        $buffer = [byte[]]::new(1048576)
        $count = $stream.Read($buffer, 0, $buffer.Length)
        return [System.Text.Encoding]::UTF8.GetString($buffer, 0, $count)
    }
    finally { $stream.Dispose() }
}

function Invoke-BoundedNative {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string[]]$Arguments,
        [Parameter(Mandatory = $true)][string]$Operation,
        [Parameter(Mandatory = $true)][string]$OutputDirectory,
        [Parameter(Mandatory = $true)][int]$TimeoutSeconds
    )
    $stdoutPath = Join-Path $OutputDirectory "$Operation.stdout.txt"
    $stderrPath = Join-Path $OutputDirectory "$Operation.stderr.txt"
    $exitPath = Join-Path $OutputDirectory "$Operation.exit-code.txt"
    $processPath = Join-Path $OutputDirectory "$Operation.process.json"
    $argumentLine = (($Arguments | ForEach-Object { ConvertTo-NativeArgument -Value $_ }) -join ' ')
    $startedAt = [DateTime]::UtcNow
    $child = Start-Process -FilePath $Path -ArgumentList $argumentLine -PassThru -NoNewWindow `
        -RedirectStandardOutput $stdoutPath -RedirectStandardError $stderrPath
    $operationFailure = $null
    try {
        $child.Refresh()
        $childStartTicks = $child.StartTime.ToUniversalTime().Ticks
        [pscustomobject]@{
            operation = $Operation
            executable = $Path
            arguments = $Arguments
            pid = $child.Id
            start_time_utc = $child.StartTime.ToUniversalTime().ToString('o')
            timeout_seconds = $TimeoutSeconds
        } | ConvertTo-Json | Set-Content -LiteralPath $processPath -Encoding utf8
        if (-not $child.WaitForExit($TimeoutSeconds * 1000)) {
            [pscustomobject]@{
                operation = $Operation
                pid = $child.Id
                started_at_utc = $startedAt.ToString('o')
                timeout_seconds = $TimeoutSeconds
                stdout_path = $stdoutPath
                stderr_path = $stderrPath
                partial_output_preserved = $true
            } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $OutputDirectory "$Operation.timeout.json") -Encoding utf8
            throw "$Operation exceeded its $TimeoutSeconds second deadline; partial stdout/stderr were retained."
        }
        $child.Refresh()
        if (-not $child.HasExited -or $child.StartTime.ToUniversalTime().Ticks -ne $childStartTicks) {
            throw "$Operation process identity changed before its exit code was recorded."
        }
        $exitCode = $child.ExitCode
        $exitCode | Set-Content -LiteralPath $exitPath -Encoding ascii
    }
    catch {
        $operationFailure = $_.Exception.Message
    }
    finally {
        try {
            $child.Refresh()
            if (-not $child.HasExited) {
                $child.Kill()
                if (-not $child.WaitForExit(5000)) { throw "$Operation owned process did not stop within 5 seconds." }
            }
        }
        catch {
            if ($null -eq $operationFailure) { $operationFailure = $_.Exception.Message }
            else { $operationFailure += "; owned-process cleanup: $($_.Exception.Message)" }
        }
    }
    if ($null -ne $operationFailure) { throw $operationFailure }
    return [pscustomobject]@{
        ExitCode = $exitCode
        StdoutPath = $stdoutPath
        StderrPath = $stderrPath
        Text = ((Read-BoundedText -Path $stdoutPath) + "`n" + (Read-BoundedText -Path $stderrPath))
    }
}

function Assert-NoActiveWprRecording {
    param([Parameter(Mandatory = $true)][string]$Text)
    $noRecording = $Text -match '(?im)^\s*WPR is not recording\.?\s*$' -or
        $Text -match '(?im)^\s*Status\s*:\s*Not Recording\s*$' -or
        $Text -match '(?i)there is no trace recording in progress|no recording is in progress|no active recording'
    if (-not $noRecording) {
        throw 'WPR status did not explicitly establish that no recording is active; diagnostic recording was not started.'
    }
}

function Assert-PackagedProcessIdentity {
    param(
        [Parameter(Mandatory = $true)][System.Diagnostics.Process]$ExpectedProcess,
        [Parameter(Mandatory = $true)][string]$ExpectedPath,
        [Parameter(Mandatory = $true)][string]$ExpectedSha256,
        [Parameter(Mandatory = $true)][long]$ExpectedStartTimeTicks
    )
    $ExpectedProcess.Refresh()
    if ($ExpectedProcess.HasExited) { return $false }
    $actual = Get-Process -Id $ExpectedProcess.Id -ErrorAction Stop
    if ([string]::IsNullOrWhiteSpace($actual.Path)) { throw 'Cannot determine diagnostic process executable path.' }
    $actualPath = (Resolve-Path -LiteralPath $actual.Path -ErrorAction Stop).ProviderPath
    if (-not [string]::Equals($actualPath, $ExpectedPath, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Diagnostic process executable path changed; refusing to stop an unverified PID.'
    }
    if ($actual.StartTime.ToUniversalTime().Ticks -ne $ExpectedStartTimeTicks) {
        throw 'Diagnostic process start time changed; refusing to stop a reused PID.'
    }
    $actualSha256 = (Get-FileHash -LiteralPath $actualPath -Algorithm SHA256 -ErrorAction Stop).Hash
    if ($actualSha256 -ne $ExpectedSha256) {
        throw 'Diagnostic process executable hash changed; refusing to stop an unverified PID.'
    }
    return $true
}
