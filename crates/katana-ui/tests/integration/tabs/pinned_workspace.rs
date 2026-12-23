use super::*;

#[test]
fn document_tabs_start_immediately_below_workspace_tabs() {
    let mut harness = setup_harness();
    harness.step();
    harness.state_mut().app_state_mut().layout.show_explorer = false;

    let workspace = fresh_temp_dir("katana_workspace_tab_no_scrollbar_gutter");
    let readme = workspace.join("README.md");
    std::fs::write(&readme, "# README").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenMultipleDocuments(vec![readme]));
    harness.run_steps(20);

    let workspace_title_rect = topmost_label_rect(&harness, &workspace_name(&workspace));
    let workspace_border = workspace_tab_border_rects(&harness)
        .into_iter()
        .find(|rect| rect.contains(workspace_title_rect.center()))
        .expect("workspace tab border for title");
    let document_border = document_tab_border(&harness, "README.md");
    let gap = document_border.top() - workspace_border.bottom();

    assert!(
        (-1.0..=12.0).contains(&gap),
        "workspace tab row must not reserve hidden horizontal scrollbar gutter, got vertical gap {gap}: {workspace_border:?} -> {document_border:?}"
    );
}

#[test]
fn pinned_explorer_keeps_document_tabs_in_content_area() {
    let mut harness = setup_harness();
    harness.step();
    harness.state_mut().app_state_mut().layout.show_explorer = true;

    let workspace = fresh_temp_dir("katana_pinned_explorer_document_tab_offset");
    let readme = workspace.join("README.md");
    std::fs::write(&readme, "# README").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenMultipleDocuments(vec![readme]));
    harness.run_steps(20);

    let document_border = document_tab_border(&harness, "README.md");

    assert!(
        document_border.left() >= 200.0,
        "pinned explorer must reserve left content area before document tabs, got {document_border:?}"
    );
}
