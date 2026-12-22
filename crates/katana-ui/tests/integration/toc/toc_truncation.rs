use super::*;

#[test]
fn test_integration_toc_panel_truncates_long_headings() {
    /* WHY: UI Layout stability check: Verify that extremely long headings in TOC do not cause the panel to overflow its max width. */
    let mut harness = setup_harness();
    harness.step();

    let temp_dir = fresh_temp_dir("katana_test_toc_truncate");
    let test_file = temp_dir.join("toc_truncate.md");
    let very_long_text = "This is a very very very very very very very very very very very very very very very very very extremely long heading that should definitely be truncated".to_string();
    let content = format!("# {}\n\nSome text.", very_long_text);
    std::fs::write(&test_file, content).unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(temp_dir.clone()));
    wait_for_workspace_load(&mut harness);
    let abs_path = test_file.canonicalize().unwrap_or(test_file.clone());
    harness
        .state_mut()
        .trigger_action(AppAction::SelectDocument(abs_path));

    for _ in 0..20 {
        harness.step();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    harness.state_mut().trigger_action(AppAction::ToggleToc);

    for _ in 0..10 {
        harness.step();
    }

    let toc_visible = harness.state_mut().app_state_mut().layout.show_toc;
    assert!(toc_visible, "TOC should be visible");

    let toc_title = I18nOps::get().toc.title.clone();
    let panel_node = harness.get_by_label(&toc_title);

    let panel_width = panel_node.rect().width();
    assert!(
        panel_width <= 550.0,
        "TOC Panel width ({}) should be constrained to TOC_MAX_WIDTH (~500)",
        panel_width
    );

    let _ = std::fs::remove_dir_all(&temp_dir);
}
