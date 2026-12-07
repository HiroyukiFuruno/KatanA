#[cfg(target_os = "macos")]
use super::{MACOS_APP_BUNDLE_NAME, require_extracted_sidecar};
#[cfg(target_os = "macos")]
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[cfg(test)]
#[path = "platform_tests.rs"]
mod tests;

#[cfg(target_os = "macos")]
pub(super) fn prepare_extracted_update(
    extract_dir: &Path,
    target_app_path: &Path,
) -> anyhow::Result<(PathBuf, &'static str)> {
    let app_name = target_app_path
        .file_name()
        .unwrap_or_else(|| OsStr::new(MACOS_APP_BUNDLE_NAME));
    let extracted_app_path = extract_dir.join(app_name);

    /* WHY: sidecar より先に bundle の Info.plist を検証する。 */
    if !extracted_app_path.exists() || !extracted_app_path.join("Contents/Info.plist").exists() {
        anyhow::bail!("Extracted update does not contain a valid application bundle");
    }
    require_extracted_sidecar(
        &extracted_app_path.join("Contents/MacOS"),
        "kdv-office-worker",
    )?;

    Ok((extracted_app_path, "relauncher.sh"))
}

#[cfg(target_os = "windows")]
pub(super) fn prepare_extracted_update(
    extract_dir: &Path,
    _target_app_path: &Path,
) -> anyhow::Result<(PathBuf, &'static str)> {
    prepare_file_update(
        extract_dir,
        super::extracted_file::WINDOWS_EXECUTABLE_NAME,
        "kdv-office-worker.exe",
        "relauncher.ps1",
        super::extracted_file::ExtractedFileFallback::RegularFile,
    )
}

#[cfg(target_os = "linux")]
pub(super) fn prepare_extracted_update(
    extract_dir: &Path,
    _target_app_path: &Path,
) -> anyhow::Result<(PathBuf, &'static str)> {
    prepare_file_update(
        extract_dir,
        super::extracted_file::LINUX_EXECUTABLE_NAME,
        "kdv-office-worker",
        "relauncher.sh",
        super::extracted_file::ExtractedFileFallback::ExecutableRegularFile,
    )
}

#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn prepare_file_update(
    extract_dir: &Path,
    executable_name: &str,
    worker_name: &str,
    relauncher_name: &'static str,
    fallback: super::extracted_file::ExtractedFileFallback,
) -> anyhow::Result<(PathBuf, &'static str)> {
    let extracted_app_path =
        super::extracted_file::resolve_extracted_file(extract_dir, executable_name, fallback)?;
    super::require_extracted_sidecar(extract_dir, worker_name)?;
    if std::fs::canonicalize(&extracted_app_path)?
        == std::fs::canonicalize(extract_dir.join(worker_name))?
    {
        anyhow::bail!("Extracted update does not contain an application executable");
    }
    Ok((extracted_app_path, relauncher_name))
}
