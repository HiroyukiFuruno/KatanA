fn run_language_change_test_in_child(test_name: &str, marker: &str) -> bool {
    if std::env::var_os(marker).is_some() {
        return false;
    }

    let isolated = tempfile::tempdir().expect("isolated language test environment");
    let executable = std::env::current_exe().expect("test executable");
    let status = katana_core::system::ProcessService::create_command(
        executable.to_str().expect("UTF-8 test executable"),
    )
    .args([test_name, "--exact"])
    .env(marker, "1")
    .env("KATANA_CONFIG_DIR", isolated.path())
    .env("TMPDIR", isolated.path())
    .env("TEMP", isolated.path())
    .env("TMP", isolated.path())
    .status()
    .expect("run isolated language test");
    assert!(status.success());
    true
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "shell_cases/mod.rs"]
mod tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "shell_extra/mod.rs"]
mod tests_extra;
