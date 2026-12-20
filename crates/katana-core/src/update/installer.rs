use super::types::{UpdateDownloadOps, UpdateInstallerOps, UpdatePreparation};
use crate::update::UpdateProgress;
use std::path::Path;

#[cfg(any(target_os = "windows", target_os = "linux", test))]
mod extracted_file;
mod platform;
#[cfg(test)]
#[cfg(unix)]
mod tests;

#[cfg(target_os = "macos")]
const MACOS_APP_BUNDLE_NAME: &str = "KatanA Desktop.app";

impl UpdateInstallerOps {
    pub fn prepare_update<F>(
        download_url: &str,
        target_app_path: &Path,
        mut on_progress: F,
    ) -> anyhow::Result<UpdatePreparation>
    where
        F: FnMut(UpdateProgress),
    {
        let temp_dir = tempfile::tempdir()?;
        /* WHY: Determine the archive extension from the URL or fallback to platform standard. */
        let extension = if download_url.ends_with(".tar.gz") {
            "tar.gz"
        } else {
            "zip"
        };
        let archive_path = temp_dir.path().join(format!("update.{}", extension));

        UpdateDownloadOps::download_update(download_url, &archive_path, &mut on_progress)?;
        super::download::storage::UpdateStorageOps::check_archive(&archive_path, target_app_path)?;

        let extract_dir = temp_dir.path().join("extracted");
        std::fs::create_dir_all(&extract_dir)?;
        UpdateDownloadOps::extract_update(&archive_path, &extract_dir, &mut on_progress)?;

        let (extracted_app_path, relauncher_name) =
            platform::prepare_extracted_update(&extract_dir, target_app_path)?;
        build_update_preparation(
            temp_dir,
            target_app_path,
            extracted_app_path,
            relauncher_name,
        )
    }

    pub fn execute_relauncher(prep: UpdatePreparation) -> anyhow::Result<()> {
        Self::execute_relauncher_with_cleanup(prep, || {})
    }

    pub fn execute_relauncher_with_cleanup(
        prep: UpdatePreparation,
        before_exit: impl FnOnce(),
    ) -> anyhow::Result<()> {
        spawn_relauncher(&prep)?;
        /* WHY: 起動に失敗した場合は通常のdropで一時ファイルを削除する。 */
        let _temp_path = prep.temp_dir.keep();
        /* WHY: process::exit では呼び出し元の終了処理やデストラクタが実行されない。 */
        before_exit();
        std::process::exit(0);
    }
}

fn spawn_relauncher(prep: &UpdatePreparation) -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let parent_pid = std::process::id().to_string();
        crate::system::ProcessService::create_command("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                prep.script_path.to_str().unwrap_or(""),
                &parent_pid,
            ])
            /* WHY: The GUI parent has no console; inheriting stdio would give PowerShell
             * INVALID_HANDLE values.  Explicitly detach to null for stable behaviour. */
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        crate::system::ProcessService::create_command(prep.script_path.to_str().unwrap_or(""))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()?;
    }
    Ok(())
}

impl UpdateInstallerOps {
    pub fn generate_relauncher_script(
        extracted_app: &Path,
        target_app: &Path,
        script_path: &Path,
        temp_dir_path: &Path,
    ) -> anyhow::Result<()> {
        let content = crate::update::scripts::UpdateScriptOps::generate_script_content(
            target_app,
            extracted_app,
            temp_dir_path,
        );
        std::fs::write(script_path, content)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            const RELAUNCHER_SCRIPT_PERMISSIONS: u32 = 0o755;

            let mut perms = std::fs::metadata(script_path)?.permissions();
            perms.set_mode(RELAUNCHER_SCRIPT_PERMISSIONS);
            std::fs::set_permissions(script_path, perms)?;
        }

        Ok(())
    }
}

fn build_update_preparation(
    temp_dir: tempfile::TempDir,
    target_app_path: &Path,
    extracted_app_path: std::path::PathBuf,
    relauncher_name: &str,
) -> anyhow::Result<UpdatePreparation> {
    let script_path = temp_dir.path().join(relauncher_name);
    UpdateInstallerOps::generate_relauncher_script(
        &extracted_app_path,
        target_app_path,
        &script_path,
        temp_dir.path(),
    )?;

    Ok(UpdatePreparation {
        temp_dir,
        app_bundle_path: extracted_app_path,
        script_path,
    })
}

fn require_extracted_sidecar(directory: &Path, name: &str) -> anyhow::Result<()> {
    let path = directory.join(name);
    if !std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_file()) {
        anyhow::bail!(
            "Extracted update does not contain required sidecar `{}`",
            path.display()
        );
    }
    Ok(())
}
