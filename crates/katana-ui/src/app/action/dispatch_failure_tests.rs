#[test]
fn restart_actions_keep_app_open_on_actual_spawn_failure() {
    if let Some(mode) = std::env::var_os(CHILD) {
        run_failed_child(mode);
        return;
    }
    let mut failures = Vec::new();
    for mode in ["confirm", "install"] {
        if let Some(error) = run_failed_case(mode) {
            failures.push(error);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
