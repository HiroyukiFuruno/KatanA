use std::path::Path;

const WINDOWS_SCRIPT_TEMPLATE: &str = r###"param($parentPid);
$ErrorActionPreference = 'SilentlyContinue';
$ProgressPreference = 'SilentlyContinue';
$target = '{target}';
$bak = '{target}.bak';
$extracted = '{extracted}';
$targetSidecar = '{target_sidecar}';
$sidecarBak = '{target_sidecar}.bak';
$extractedSidecar = '{extracted_sidecar}';
$logDir = Join-Path $env:LOCALAPPDATA 'KatanA';
$logPath = Join-Path $logDir 'update.log';

function Write-UpdateLog($phase, $result, $reason) {
    if (-not (Test-Path $logDir)) { New-Item -ItemType Directory -Force -Path $logDir | Out-Null }
    Add-Content -Path $logPath -Value ((Get-Date -Format o), $phase, $result, $target, $reason -join ' ');
}

if ($parentPid -as [int]) {
    Wait-Process -Id ([int]$parentPid) -Timeout 30 -ErrorAction SilentlyContinue;
}

if (Test-Path $bak) { Remove-Item -Force $bak -ErrorAction SilentlyContinue };
if (Test-Path $sidecarBak) { Remove-Item -Force $sidecarBak -ErrorAction SilentlyContinue };

$success = $false;
for ($retryCount = 0; $retryCount -lt 30; $retryCount++) {
    try {
        if ((Test-Path $target) -and (-not (Test-Path $bak))) {
            Move-Item -Force $target $bak -ErrorAction Stop;
        }
        if ((Test-Path $targetSidecar) -and (-not (Test-Path $sidecarBak))) {
            Move-Item -Force $targetSidecar $sidecarBak -ErrorAction Stop;
        }
        Copy-Item -Force $extractedSidecar $targetSidecar -ErrorAction Stop;
        Move-Item -Force $extracted $target -ErrorAction Stop;
        $success = $true;
        Write-UpdateLog 'update' 'ok' \"retry=$retryCount\";
        break;
    } catch {
        Write-UpdateLog 'update' 'retry' \"retry=$retryCount error=$($_.Exception.Message)\";
    }
    Start-Sleep -s 1;
}

if ($success) {
    Remove-Item -Force $bak -ErrorAction SilentlyContinue;
    Remove-Item -Force $sidecarBak -ErrorAction SilentlyContinue;
    Start-Process $target -WorkingDirectory (Split-Path $target);
    Write-UpdateLog 'launch' 'ok' '';
} else {
    if (Test-Path $bak) {
        Move-Item -Force $bak $target -ErrorAction SilentlyContinue;
    }
    Remove-Item -Force $targetSidecar -ErrorAction SilentlyContinue;
    if (Test-Path $sidecarBak) {
        Move-Item -Force $sidecarBak $targetSidecar -ErrorAction SilentlyContinue;
    }
    Write-UpdateLog 'rollback' 'done' '';
    Add-Type -AssemblyName PresentationFramework;
    $msg = \"Could not complete the application update. The original version has been restored.`n`nDetails: $logPath\";
    [System.Windows.MessageBox]::Show($msg, 'Update Failed', 'OK', 'Error') | Out-Null;
}

# Best effort cleanup
Start-Sleep -s 2;
Remove-Item -Recurse -Force '{temp_dir}' -ErrorAction SilentlyContinue;
"###;

pub(super) fn generate_script_content(target: &Path, extracted: &Path, temp: &Path) -> String {
    let target_sidecar = sidecar_path(target, "kdv-office-worker.exe");
    let extracted_sidecar = sidecar_path(extracted, "kdv-office-worker.exe");
    WINDOWS_SCRIPT_TEMPLATE
        .replace("{target}", &escape_path(target))
        .replace("{extracted}", &escape_path(extracted))
        .replace("{temp_dir}", &escape_path(temp))
        .replace("{target_sidecar}", &target_sidecar)
        .replace("{extracted_sidecar}", &extracted_sidecar)
        .replace("\\\"", "\"")
}

fn sidecar_path(app: &Path, name: &str) -> String {
    app.parent()
        .unwrap_or_else(|| Path::new(""))
        .join(name)
        .display()
        .to_string()
        .replace("'", "''")
}

fn escape_path(path: &Path) -> String {
    path.display().to_string().replace("'", "''")
}
