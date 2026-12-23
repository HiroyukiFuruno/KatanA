use super::*;

#[test]
fn workspace_tabs_can_be_reordered_by_dragging() {
    let mut harness = setup_harness();
    harness.step();

    let first_workspace = fresh_temp_dir("katana_workspace_tab_drag_a");
    let second_workspace = fresh_temp_dir("katana_workspace_tab_drag_b");
    let third_workspace = fresh_temp_dir("katana_workspace_tab_drag_c");
    std::fs::write(first_workspace.join("a.md"), "# A").unwrap();
    std::fs::write(second_workspace.join("b.md"), "# B").unwrap();
    std::fs::write(third_workspace.join("c.md"), "# C").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(first_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(second_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(third_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let first_tab = workspace_tab_border_for_label(&harness, &workspace_name(&first_workspace));
    let last_tab = workspace_tab_border_for_label(&harness, &workspace_name(&third_workspace));
    let target = egui::pos2(last_tab.right() + 24.0, last_tab.center().y);

    harness.hover_at(first_tab.center());
    harness.step();
    harness.drag_at(first_tab.center());
    harness.step();
    harness.hover_at(target);
    harness.run_steps(3);
    harness.drop_at(target);
    harness.run_steps(10);

    let first_path = first_workspace.display().to_string();
    let second_path = second_workspace.display().to_string();
    let third_path = third_workspace.display().to_string();
    let open_tabs = harness
        .state_mut()
        .app_state_mut()
        .global_workspace
        .state()
        .open_workspace_tabs
        .clone();
    assert_eq!(open_tabs, [second_path, third_path, first_path]);
}

#[test]
fn workspace_tab_drag_ghost_stays_on_workspace_tab_row() {
    let mut harness = setup_harness();
    harness.step();

    let first_workspace = fresh_temp_dir("katana_workspace_tab_ghost_a");
    let second_workspace = fresh_temp_dir("katana_workspace_tab_ghost_b");
    let third_workspace = fresh_temp_dir("katana_workspace_tab_ghost_c");
    std::fs::write(first_workspace.join("a.md"), "# A").unwrap();
    std::fs::write(second_workspace.join("b.md"), "# B").unwrap();
    std::fs::write(third_workspace.join("c.md"), "# C").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(first_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(second_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(third_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let first_name = workspace_name(&first_workspace);
    let first_tab = workspace_tab_border_for_label(&harness, &first_name);
    let last_tab = workspace_tab_border_for_label(&harness, &workspace_name(&third_workspace));
    let target = egui::pos2(last_tab.right() + 24.0, last_tab.center().y);

    harness.hover_at(first_tab.center());
    harness.step();
    harness.drag_at(first_tab.center());
    harness.step();
    harness.hover_at(target);
    harness.run_steps(3);

    let label_rects: Vec<_> = harness
        .query_all_by_label(&first_name)
        .map(|node| node.rect())
        .collect();
    assert!(
        label_rects.len() >= 2,
        "workspace drag must render a ghost label as document tabs do: {label_rects:?}"
    );
    assert!(
        label_rects
            .iter()
            .all(|rect| rect.top() >= first_tab.top() - 1.0),
        "workspace drag ghost must stay on the workspace tab row, not at viewport origin: row={first_tab:?}, labels={label_rects:?}"
    );
}

#[test]
fn workspace_tab_drag_shows_drop_indicator() {
    let mut harness = setup_harness();
    harness.step();

    let first_workspace = fresh_temp_dir("katana_workspace_tab_indicator_a");
    let second_workspace = fresh_temp_dir("katana_workspace_tab_indicator_b");
    let third_workspace = fresh_temp_dir("katana_workspace_tab_indicator_c");
    std::fs::write(first_workspace.join("a.md"), "# A").unwrap();
    std::fs::write(second_workspace.join("b.md"), "# B").unwrap();
    std::fs::write(third_workspace.join("c.md"), "# C").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(first_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(second_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(third_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let first_tab = workspace_tab_border_for_label(&harness, &workspace_name(&first_workspace));
    let last_tab = workspace_tab_border_for_label(&harness, &workspace_name(&third_workspace));
    let target = egui::pos2(last_tab.right() + 24.0, last_tab.center().y);

    harness.hover_at(first_tab.center());
    harness.step();
    harness.drag_at(first_tab.center());
    harness.step();
    harness.hover_at(target);
    harness.run_steps(3);

    assert!(
        workspace_drop_indicator_visible(&harness, first_tab),
        "workspace tab drag must show a document-tab-style drop indicator on the tab row"
    );
}
