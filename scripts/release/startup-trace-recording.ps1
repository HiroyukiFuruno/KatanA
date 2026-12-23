    $resolvedExecutable = (Resolve-Path -LiteralPath $ExecutablePath -ErrorAction Stop).ProviderPath
    if (-not (Test-Path -LiteralPath $resolvedExecutable -PathType Leaf)) {
        throw 'Packaged Windows executable is missing.'
    }
    $diagnostics = (Resolve-Path -LiteralPath $DiagnosticsDirectory -ErrorAction Stop).ProviderPath
    if (-not (Test-Path -LiteralPath $diagnostics -PathType Container)) {
        throw 'Windows diagnostics directory is missing.'
    }
    if ($WaitStacks) {
        $preparedWprProfile = & (Join-Path $PSScriptRoot 'prepare-windows-startup-wpr-profile.ps1') `
            -DiagnosticsDirectory $diagnostics
        $wprProfilePath = $preparedWprProfile.profile_path
        $wprProfileName = $preparedWprProfile.profile_name
        $wprProfileSha256 = $preparedWprProfile.sha256
    }
    $expectedSha256 = (Get-FileHash -LiteralPath $resolvedExecutable -Algorithm SHA256 -ErrorAction Stop).Hash
    $wprCommand = Get-Command -Name 'wpr.exe' -ErrorAction SilentlyContinue
    $tracerptCommand = Get-Command -Name 'tracerpt.exe' -ErrorAction SilentlyContinue
    [pscustomobject]@{
        wpr = $(if ($null -eq $wprCommand) { $null } else { $wprCommand.Source })
        tracerpt = $(if ($null -eq $tracerptCommand) { $null } else { $tracerptCommand.Source })
        powershell = $PSVersionTable.PSVersion.ToString()
    } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $diagnostics 'trace-tools.json') -Encoding utf8
    if ($null -eq $wprCommand) { throw 'wpr.exe is unavailable; Windows startup diagnosis was not run.' }

    $wprFileVersion = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($wprCommand.Source).FileVersion
    [pscustomobject]@{ path = $wprCommand.Source; file_version = $wprFileVersion } |
        ConvertTo-Json | Set-Content -LiteralPath (Join-Path $diagnostics 'wpr-file-version.json') -Encoding utf8
    if ($WaitStacks) {
        $gpuProfilePath = Join-Path $diagnostics 'GPU.Verbose.wprp'
        $desktopProfilePath = Join-Path $diagnostics 'DesktopComposition.Verbose.wprp'
        foreach ($path in @($gpuProfilePath, $desktopProfilePath, (Join-Path $diagnostics 'wpr-profile-selection.json'))) {
            if (Test-Path -LiteralPath $path) { throw "Refusing to overwrite WPR graphics-profile evidence: $path" }
        }
        $graphicsProfileEvidence = [ordered]@{
            requested_profile = 'KatanAWaitStacks.Verbose.Memory'
            profile_path = $wprProfilePath
            profile_sha256 = $wprProfileSha256
            requested_profiles = @('KatanAWaitStacks.Verbose.Memory', 'GPU.Verbose.Memory', 'DesktopComposition.Verbose.Memory')
            wpr_path = $wprCommand.Source
            wpr_file_version = $wprFileVersion
            definitions = [ordered]@{
                'GPU.Verbose' = @{ path = $gpuProfilePath; sha256 = $null }
                'DesktopComposition.Verbose' = @{ path = $desktopProfilePath; sha256 = $null }
                'KatanAWaitStacks.Verbose' = @{ path = $wprProfilePath; sha256 = $wprProfileSha256 }
            }
            start_exit_code = $null
            status_exit_code = $null
            actual_status = $null
            interpretation = $null
        }
        $graphicsProfileEvidence | ConvertTo-Json -Depth 5 |
            Set-Content -LiteralPath (Join-Path $diagnostics 'wpr-profile-selection.json') -Encoding utf8
        foreach ($profile in @(
            @{ name = 'GPU.Verbose'; path = $gpuProfilePath; operation = 'wpr-export-gpu-profile' },
            @{ name = 'DesktopComposition.Verbose'; path = $desktopProfilePath; operation = 'wpr-export-desktop-composition-profile' }
        )) {
            $export = Invoke-BoundedNative -Path $wprCommand.Source `
                -Arguments @('-exportprofile', $profile.name, $profile.path) `
                -Operation $profile.operation -OutputDirectory $diagnostics -TimeoutSeconds 30
            if ($export.ExitCode -ne 0) { throw "WPR export of $($profile.name) failed with exit code $($export.ExitCode)." }
            if (-not (Test-Path -LiteralPath $profile.path -PathType Leaf)) {
                throw "WPR export of $($profile.name) did not produce its definition file."
            }
            $graphicsProfileEvidence.definitions[$profile.name].sha256 =
                (Get-FileHash -LiteralPath $profile.path -Algorithm SHA256 -ErrorAction Stop).Hash
            $graphicsProfileEvidence | ConvertTo-Json -Depth 5 |
                Set-Content -LiteralPath (Join-Path $diagnostics 'wpr-profile-selection.json') -Encoding utf8
        }
    }
    $help = Invoke-BoundedNative -Path $wprCommand.Source -Arguments @('-help', 'advanced') `
        -Operation 'wpr-help-advanced' -OutputDirectory $diagnostics -TimeoutSeconds 30
    if ($help.ExitCode -ne 0 -or $help.Text -notmatch '(?i)-instancename') {
        throw 'WPR advanced help did not confirm -instancename support; no default-instance fallback is allowed.'
    }
    $profileArguments = @('-profiles')
    if ($WaitStacks) { $profileArguments = @('-profiles', $wprProfilePath) }
    $profiles = Invoke-BoundedNative -Path $wprCommand.Source -Arguments $profileArguments `
        -Operation 'wpr-profiles' -OutputDirectory $diagnostics -TimeoutSeconds 30
    if ($profiles.ExitCode -ne 0) { throw "wpr -profiles failed with exit code $($profiles.ExitCode)." }
    if ($WaitStacks) {
        if ($profiles.Text -notmatch '(?im)^\s*KatanAWaitStacks(?:\s|$)') {
            throw 'The fixed wait-stack profile is not listed by WPR; no alternate profile was selected.'
        }
    }
    elseif ($profiles.Text -notmatch '(?im)^\s*GeneralProfile(?:\s|$)') {
        throw 'GeneralProfile is not listed by wpr -profiles; no alternate profile was selected.'
    }
    $beforeStatus = Invoke-BoundedNative -Path $wprCommand.Source -Arguments @('-status') `
        -Operation 'wpr-status-before' -OutputDirectory $diagnostics -TimeoutSeconds 30
    if ($beforeStatus.ExitCode -ne 0) { throw "wpr -status failed with exit code $($beforeStatus.ExitCode)." }
    Assert-NoActiveWprRecording -Text $beforeStatus.Text

    $wprInstance = "KatanAStartupDiag-$([guid]::NewGuid().ToString('N'))"
    $etl = Join-Path $diagnostics 'windows-startup-diagnostic.etl'
    [pscustomobject]@{
        instance_name = $wprInstance
        profile = $wprProfileName
        profile_sha256 = $wprProfileSha256
        profile_path = $wprProfilePath
        etl_path = $etl
        start_attempted = $true
        ownership_scope = 'unique instance name only; never stops the default WPR instance'
        recorded_at_utc = [DateTime]::UtcNow.ToString('o')
    } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $diagnostics 'wpr-ownership.json') -Encoding utf8
    $wprStartAttempted = $true
    $startArguments = @('-start', 'GeneralProfile', '-instancename', $wprInstance)
    $startOperation = 'wpr-start'
    if ($WaitStacks) {
        $startArguments = @(
            '-start', "$wprProfilePath!KatanAWaitStacks.Verbose",
            '-start', "$gpuProfilePath!GPU.Verbose",
            '-start', "$desktopProfilePath!DesktopComposition.Verbose",
            '-instancename', $wprInstance
        )
        $startOperation = 'wpr-start-wait-stacks'
    }
    $start = Invoke-BoundedNative -Path $wprCommand.Source -Arguments $startArguments `
        -Operation $startOperation -OutputDirectory $diagnostics -TimeoutSeconds 30
    if ($WaitStacks) {
        $graphicsProfileEvidence.start_exit_code = $start.ExitCode
        $graphicsProfileEvidence | ConvertTo-Json -Depth 5 |
            Set-Content -LiteralPath (Join-Path $diagnostics 'wpr-profile-selection.json') -Encoding utf8
    }
    if ($start.ExitCode -ne 0) { throw "WPR profile start failed with exit code $($start.ExitCode)." }
    if ($WaitStacks) {
        $profileStatus = Invoke-BoundedNative -Path $wprCommand.Source `
            -Arguments @('-status', 'profiles', '-instancename', $wprInstance) `
            -Operation 'wpr-profile-status' -OutputDirectory $diagnostics -TimeoutSeconds 30
        $graphicsStatusMatches = @(
            @('KatanAWaitStacks\.Verbose\.Memory', 'GPU\.Verbose\.Memory', 'DesktopComposition\.Verbose\.Memory') |
                Where-Object { $profileStatus.Text -match $_ }
        )
        $graphicsProfileEvidence.status_exit_code = $profileStatus.ExitCode
        $graphicsProfileEvidence.actual_status = $profileStatus.Text
        $graphicsProfileEvidence.interpretation = 'Profile selection evidence only; event availability must be checked in the retained ETL.'
        $graphicsProfileEvidence | ConvertTo-Json -Depth 5 |
            Set-Content -LiteralPath (Join-Path $diagnostics 'wpr-profile-selection.json') -Encoding utf8
        if ($profileStatus.ExitCode -ne 0 -or $graphicsStatusMatches.Count -ne 3) {
            throw 'WPR status did not confirm all requested wait-stack and graphics profiles are active in memory mode.'
        }
    }
    $ownedStatus = Invoke-BoundedNative -Path $wprCommand.Source `
        -Arguments @('-status', '-instancename', $wprInstance) `
        -Operation 'wpr-status-owned' -OutputDirectory $diagnostics -TimeoutSeconds 30
    if ($ownedStatus.ExitCode -ne 0) { throw "WPR owned-instance status failed with exit code $($ownedStatus.ExitCode)." }
    if ($ownedStatus.Text -notmatch '(?im)^\s*WPR recording is in progress\.{0,3}\s*$' -and
        $ownedStatus.Text -notmatch '(?im)^\s*WPR is recording\.?\s*$' -and
        $ownedStatus.Text -notmatch '(?im)^\s*Status\s*:\s*Recording\s*$') {
        throw 'WPR status did not confirm the unique diagnostic instance is recording.'
    }
    $collectorsBefore = Invoke-BoundedNative -Path $wprCommand.Source `
        -Arguments @('-status', 'collectors', '-details', '-instancename', $wprInstance) `
        -Operation 'wpr-collectors-before' -OutputDirectory $diagnostics -TimeoutSeconds 30
    if ($collectorsBefore.ExitCode -ne 0) { throw "Collector status failed before capture: $($collectorsBefore.ExitCode)." }
