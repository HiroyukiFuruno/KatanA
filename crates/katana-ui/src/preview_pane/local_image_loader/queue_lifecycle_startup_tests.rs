#[test]
fn full_global_queue_retries_visible_image_after_worker_completion() {
    run_child("completion");
}

#[test]
fn full_global_queue_retries_visible_image_after_queued_work_is_cancelled() {
    run_child("cancellation");
}

fn run_child(scenario: &str) {
    let child_test = format!(
        "{}::global_queue_lifecycle_child",
        module_path!()
            .strip_prefix("katana_ui::")
            .expect("module path")
    );
    let executable = std::env::current_exe().expect("test executable");
    let output = ProcessService::create_command(executable.to_str().expect("executable path"))
        .args(["--exact", &child_test, "--nocapture"])
        .env(CHILD_ENV, "1")
        .env(SCENARIO_ENV, scenario)
        .output()
        .expect("spawn isolated global-pool child test");
    assert!(String::from_utf8_lossy(&output.stdout).contains("running 1 test"));
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
