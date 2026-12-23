[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$ExecutablePath,
    [Parameter(Mandatory = $true)]
    [string]$DiagnosticsDirectory,
    [switch]$WaitStacks
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$failure = $null
$wprStartAttempted = $false
$wprInstance = $null
$wprCommand = $null
$tracerptCommand = $null
$process = $null
$processStartTicks = $null
$resolvedExecutable = $null
$expectedSha256 = $null
$wprProfilePath = $null
$wprProfileName = 'GeneralProfile'
$wprProfileSha256 = $null
$graphicsProfileEvidence = $null

. (Join-Path $PSScriptRoot 'startup-trace-native.ps1')
try {
    . (Join-Path $PSScriptRoot 'startup-trace-recording.ps1')
    $nonce = [guid]::NewGuid().ToString('N')
    $config = Join-Path $diagnostics "empty-config-$nonce"
    New-Item -ItemType Directory -Path $config -ErrorAction Stop | Out-Null
    $heartbeat = Join-Path $diagnostics "heartbeat-$nonce.txt"
    $stdout = Join-Path $diagnostics 'diagnostic-stdout.log'
    $stderr = Join-Path $diagnostics 'diagnostic-stderr.log'
    $oldConfig = $env:KATANA_CONFIG_DIR
    $oldHeartbeat = $env:KATANA_STARTUP_HEARTBEAT
    $oldDebug = $env:DEBUG
    $oldRustLog = $env:RUST_LOG
    try {
        $env:KATANA_CONFIG_DIR = $config
        $env:KATANA_STARTUP_HEARTBEAT = $heartbeat
        $env:DEBUG = 'true'
        $env:RUST_LOG = 'warn,katana_ui=info,katana_core=info,KatanA=info,eframe::native::run=trace,eframe::native::wgpu_integration=trace,egui_wgpu=debug,winit::platform_impl::windows::event_loop=trace'
        $process = Start-Process -FilePath $resolvedExecutable `
            -WorkingDirectory (Split-Path -Parent $resolvedExecutable) -PassThru `
            -RedirectStandardOutput $stdout -RedirectStandardError $stderr
    }
    finally {
        $env:KATANA_CONFIG_DIR = $oldConfig
        $env:KATANA_STARTUP_HEARTBEAT = $oldHeartbeat
        $env:DEBUG = $oldDebug
        $env:RUST_LOG = $oldRustLog
    }
    $process.Refresh()
    $processStartTicks = $process.StartTime.ToUniversalTime().Ticks
    [pscustomobject]@{
        executable = $resolvedExecutable
        sha256 = $expectedSha256
        pid = $process.Id
        start_time_utc = $process.StartTime.ToUniversalTime().ToString('o')
        isolated_config = $config
        heartbeat = $heartbeat
        capture_limit_seconds = 10
        stdout_path = $stdout
        stderr_path = $stderr
        note = 'Diagnostic observation only; original packaged smoke result remains authoritative.'
    } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $diagnostics 'diagnostic-process.json') -Encoding utf8

    $timer = [System.Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt 10) {
        if ($process.WaitForExit(200)) { break }
    }
    $timer.Stop()
    $process.Refresh()
    [pscustomobject]@{
        pid = $process.Id
        elapsed_seconds = [Math]::Round($timer.Elapsed.TotalSeconds, 3)
        exited_within_capture = $process.HasExited
        exit_code = $(if ($process.HasExited) { $process.ExitCode } else { $null })
        heartbeat_present = Test-Path -LiteralPath $heartbeat -PathType Leaf
        interpretation = 'Diagnostic observation only; this result does not pass or replace the original smoke.'
    } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $diagnostics 'diagnostic-observation.json') -Encoding utf8
}
catch {
    $failure = $_.Exception.Message
    if ($null -ne $DiagnosticsDirectory -and (Test-Path -LiteralPath $DiagnosticsDirectory -PathType Container)) {
        $failure | Set-Content -LiteralPath (Join-Path $DiagnosticsDirectory 'diagnostic-error.txt') -Encoding utf8 -ErrorAction Continue
    }
}
finally {
    if ($null -ne $process) {
        try {
            $process.Refresh()
            if (-not $process.HasExited) {
                $stillOwned = Assert-PackagedProcessIdentity -ExpectedProcess $process `
                    -ExpectedPath $resolvedExecutable -ExpectedSha256 $expectedSha256 `
                    -ExpectedStartTimeTicks $processStartTicks
                if ($stillOwned) {
                    $process.Kill()
                    if (-not $process.WaitForExit(5000)) { throw 'Owned diagnostic process did not exit after stop request.' }
                }
            }
        }
        catch {
            if ($null -eq $failure) { $failure = $_.Exception.Message }
        }
    }
    if ($wprStartAttempted) {
        try {
            $collectorsAfter = Invoke-BoundedNative -Path $wprCommand.Source `
                -Arguments @('-status', 'collectors', '-details', '-instancename', $wprInstance) `
                -Operation 'wpr-collectors-after' -OutputDirectory $DiagnosticsDirectory -TimeoutSeconds 30
            if ($collectorsAfter.ExitCode -ne 0) { throw "Collector status failed after capture: $($collectorsAfter.ExitCode)." }
        }
        catch {
            if ($null -eq $failure) { $failure = $_.Exception.Message }
        }
        try {
            $stop = Invoke-BoundedNative -Path $wprCommand.Source `
                -Arguments @('-stop', $etl, 'bounded packaged startup diagnosis', '-skipPdbGen', '-instancename', $wprInstance) `
                -Operation 'wpr-stop' -OutputDirectory $DiagnosticsDirectory -TimeoutSeconds 60
            if ($stop.ExitCode -ne 0) {
                $cleanupMessage = "WPR same-instance cleanup returned $($stop.ExitCode); no default/global session was touched."
                $cleanupMessage | Set-Content -LiteralPath (Join-Path $DiagnosticsDirectory 'wpr-cleanup-error.txt') -Encoding utf8
                if ($null -eq $failure) { $failure = $cleanupMessage }
            }
            if ($stop.ExitCode -eq 0 -and $null -ne $tracerptCommand -and (Test-Path -LiteralPath $etl -PathType Leaf)) {
                $conversion = Invoke-BoundedNative -Path $tracerptCommand.Source `
                    -Arguments @($etl, '-o', (Join-Path $DiagnosticsDirectory 'windows-startup-diagnostic.csv'), '-of', 'CSV', '-y') `
                    -Operation 'tracerpt-conversion' -OutputDirectory $DiagnosticsDirectory -TimeoutSeconds 60
                if ($conversion.ExitCode -ne 0) {
                    $conversionMessage = "tracerpt conversion returned $($conversion.ExitCode); ETL interpretation remains unavailable."
                    $conversionMessage | Set-Content -LiteralPath (Join-Path $DiagnosticsDirectory 'tracerpt-error.txt') -Encoding utf8
                    if ($null -eq $failure) { $failure = $conversionMessage }
                }
            }
        }
        catch {
            $cleanupMessage = $_.Exception.Message
            if (Test-Path -LiteralPath $DiagnosticsDirectory -PathType Container) {
                $cleanupMessage | Set-Content -LiteralPath (Join-Path $DiagnosticsDirectory 'wpr-cleanup-error.txt') -Encoding utf8 -ErrorAction Continue
            }
            if ($null -eq $failure) { $failure = $cleanupMessage }
        }
    }
}

if ($null -ne $failure) { throw "Windows startup diagnosis failed: $failure" }
Write-Host "Windows startup diagnosis retained in $DiagnosticsDirectory; original smoke result is unchanged."
