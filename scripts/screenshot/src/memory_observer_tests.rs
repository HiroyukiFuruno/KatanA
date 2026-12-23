use super::*;

#[test]
fn command_paths_and_arguments_are_fixed() {
    assert_eq!(VMMAP, "/usr/bin/vmmap");
    assert_eq!(HEAP, "/usr/bin/heap");
    assert_eq!(OBSERVER_TIMEOUT, Duration::from_secs(15));
}

#[test]
fn disabled_observer_does_not_spawn_or_write() {
    let dir = tempfile::tempdir().expect("temporary output directory");
    let mut observer = MemoryObserver::new(false, dir.path()).expect("observer setup");
    observer
        .observe(1, "record_runtime_snapshot")
        .expect("disabled observer is a no-op");
    assert_eq!(std::fs::read_dir(dir.path()).expect("directory").count(), 0);
}

#[test]
fn phase_rejects_path_injection() {
    let error = validate_phase("close/active").expect_err("phase must be filename-safe");
    assert!(
        error
            .to_string()
            .contains("invalid memory diagnostic phase")
    );
}

#[test]
fn output_files_are_create_new() {
    let dir = tempfile::tempdir().expect("temporary output directory");
    let path = dir.path().join("raw.stdout");
    new_output_file(&path).expect("first output file");
    let error = new_output_file(&path).expect_err("existing output must not be replaced");
    assert!(
        error
            .to_string()
            .contains("cannot create diagnostic output")
    );
}

#[cfg(unix)]
#[test]
fn output_symlink_is_not_followed() {
    let dir = tempfile::tempdir().expect("temporary output directory");
    let target = dir.path().join("target");
    std::fs::write(&target, b"keep").expect("target");
    let link = dir.path().join("raw.stdout");
    std::os::unix::fs::symlink(&target, &link).expect("symlink");
    assert!(new_output_file(&link).is_err());
    assert_eq!(std::fs::read(&target).expect("target contents"), b"keep");
}

#[cfg(target_os = "macos")]
#[test]
fn real_owned_process_probe_records_fixed_arguments() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("katana-memory-observer-owned-probe-{nonce}"));
    std::fs::create_dir_all(&dir).expect("diagnostic output");
    let mut observer = MemoryObserver::new(true, &dir).expect("macOS observer");
    observer
        .observe(7, "owned_probe")
        .expect("vmmap and heap probe");
    let manifests = std::fs::read_dir(&dir)
        .expect("diagnostic output")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"));
    let mut seen = 0;
    for entry in manifests {
        let manifest_path = entry.path();
        let manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&manifest_path).expect("manifest"))
                .expect("valid manifest");
        assert_eq!(manifest["diagnostic_only"], true);
        assert_eq!(manifest["parent_pid"], std::process::id());
        assert_eq!(manifest["phase"], "owned_probe");
        assert_eq!(manifest["args"][1], std::process::id().to_string());
        assert!(
            manifest["exit_status"]
                .as_str()
                .is_some_and(|status| status.contains("0"))
        );
        assert!(
            manifest["command_path"]
                .as_str()
                .is_some_and(|path| path == VMMAP || path == HEAP)
        );
        assert!(manifest_path.with_extension("stdout").exists());
        seen += 1;
    }
    assert_eq!(seen, 2);
    eprintln!("owned memory diagnostic raw output: {}", dir.display());
}

#[cfg(not(target_os = "macos"))]
#[test]
fn enabled_observer_rejects_unsupported_os() {
    let dir = tempfile::tempdir().expect("temporary output directory");
    let error = MemoryObserver::new(true, dir.path()).expect_err("non-macOS must reject");
    assert!(error.to_string().contains("only on macOS"));
}
