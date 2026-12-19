use std::path::Path;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

pub(crate) struct UpdateScriptOps;

impl UpdateScriptOps {
    pub(crate) fn generate_script_content(
        target_app: &Path,
        extracted_app: &Path,
        temp_dir_path: &Path,
    ) -> String {
        platform_script(target_app, extracted_app, temp_dir_path)
    }
}

#[cfg(target_os = "linux")]
fn platform_script(target: &Path, extracted: &Path, temp: &Path) -> String {
    linux::generate_script_content(target, extracted, temp)
}

#[cfg(target_os = "macos")]
fn platform_script(target: &Path, extracted: &Path, temp: &Path) -> String {
    macos::generate_script_content(target, extracted, temp)
}

#[cfg(target_os = "windows")]
fn platform_script(target: &Path, extracted: &Path, temp: &Path) -> String {
    windows::generate_script_content(target, extracted, temp)
}

#[cfg(any(target_os = "windows", test))]
fn escape_powershell_single_quoted_path(path: &Path) -> String {
    path.display().to_string().replace("'", "''")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_generate_script_content() {
        let content = UpdateScriptOps::generate_script_content(
            Path::new("target_app"),
            Path::new("extracted_app"),
            Path::new("temp_dir"),
        );

        #[cfg(target_os = "macos")]
        assert!(content.contains("mv \"extracted_app\" \"target_app\""));

        #[cfg(target_os = "windows")]
        {
            assert!(content.contains("function Write-UpdateLog"));
            assert!(content.contains("Move-Item -Force $target $bak -ErrorAction Stop;"));
            assert!(content.contains("update.log"));
            assert!(content.contains("Add-Type -AssemblyName PresentationFramework"));
            assert!(content.contains("kdv-office-worker.exe"));
            assert!(content.contains("Copy-Item -Force $extractedSidecar $targetSidecar"));
        }

        #[cfg(target_os = "linux")]
        {
            assert!(content.contains("mv \"extracted_app\" \"target_app\""));
            assert!(content.contains("EXTRACTED_SIDECAR=\"kdv-office-worker\""));
            assert!(content.contains("TARGET_SIDECAR=\"kdv-office-worker\""));
            assert!(content.contains("cp \"$EXTRACTED_SIDECAR\" \"$TARGET_SIDECAR\""));
            assert!(content.contains("rollback()"));
        }
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn linux_script_replaces_target_even_when_asset_name_differs() {
        let content = UpdateScriptOps::generate_script_content(
            Path::new("/home/linuxbrew/.linuxbrew/bin/katana-desktop"),
            Path::new("/tmp/katana-update/extracted/KatanA"),
            Path::new("/tmp/katana-update"),
        );

        assert!(content.contains("mv \"/tmp/katana-update/extracted/KatanA\" \"/home/linuxbrew/.linuxbrew/bin/katana-desktop\""));
        assert!(content.contains("chmod +x \"/home/linuxbrew/.linuxbrew/bin/katana-desktop\""));
        assert!(
            content
                .contains("EXTRACTED_SIDECAR=\"/tmp/katana-update/extracted/kdv-office-worker\"")
        );
        assert!(
            content.contains("TARGET_SIDECAR=\"/home/linuxbrew/.linuxbrew/bin/kdv-office-worker\"")
        );
        assert!(content.contains("cp \"$EXTRACTED_SIDECAR\" \"$TARGET_SIDECAR\""));
        assert!(content.contains("chmod +x \"$TARGET_SIDECAR\""));
        assert!(content.contains("\"/home/linuxbrew/.linuxbrew/bin/katana-desktop\" &"));
    }

    #[test]
    fn escape_powershell_single_quoted_path_doubles_single_quotes() {
        let escaped =
            escape_powershell_single_quoted_path(Path::new(r"C:\Users\O'Connor\AppData\Temp"));
        assert_eq!(escaped, r"C:\Users\O''Connor\AppData\Temp");
    }
}
