use std::path::Path;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "windows", test))]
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

fn render_script(template: &str, fields: &[(&str, String)]) -> String {
    let template = template.replace("\\\"", "\"");
    let mut script = String::with_capacity(template.len());
    let mut start = 0;
    /* WHY: パス自体に置換記号が含まれていても、後続の置換で書き換えない。 */
    for (index, _) in template.match_indices('{') {
        if let Some((name, path)) = fields
            .iter()
            .find(|(name, _)| template[index..].starts_with(name))
        {
            script.push_str(&template[start..index]);
            script.push_str(path);
            start = index + name.len();
        }
    }
    script.push_str(&template[start..]);
    script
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
    fn powershell_quotes_application_worker_and_cleanup_paths() {
        let target = Path::new("O'Connor").join("KatanA.exe");
        let extracted = Path::new("O'Neil").join("KatanA.exe");
        let script = windows::generate_script_content(&target, &extracted, Path::new("a'b"));
        let sep = std::path::MAIN_SEPARATOR;
        assert!(script.contains(&format!("$target = 'O''Connor{sep}KatanA.exe';")));
        assert!(script.contains(&format!("$extracted = 'O''Neil{sep}KatanA.exe';")));
        assert!(script.contains(&format!(
            "$targetSidecar = 'O''Connor{sep}kdv-office-worker.exe';"
        )));
        assert!(script.contains(&format!(
            "$extractedSidecar = 'O''Neil{sep}kdv-office-worker.exe';"
        )));
        assert!(script.contains("Remove-Item -Recurse -Force 'a''b' -ErrorAction"));
    }

    #[test]
    fn paths_containing_template_fields_are_kept_literal() {
        let target = Path::new("app-{extracted}");
        let extracted = Path::new("source-{temp_dir}-{target}");
        let temp = Path::new("update-{target}");
        let script = UpdateScriptOps::generate_script_content(target, extracted, temp);
        for path in [target, extracted, temp] {
            assert!(script.contains(path.to_str().unwrap()), "missing {path:?}");
        }
    }
}
