use super::*;

#[test]
fn workspace_tab_parent_borders_share_the_same_vertical_center() {
    let mut harness = setup_harness();
    harness.step();

    let first_workspace = fresh_temp_dir("katana_workspace_tab_center_a");
    let second_workspace = fresh_temp_dir("katana_workspace_tab_center_b");
    std::fs::write(first_workspace.join("a.md"), "# A").unwrap();
    std::fs::write(second_workspace.join("b.md"), "# B").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(first_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(second_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let _ = topmost_label_rect(&harness, &workspace_name(&first_workspace));
    let _ = topmost_label_rect(&harness, &workspace_name(&second_workspace));

    let mut borders = workspace_tab_border_rects(&harness);
    borders.sort_by(|left, right| left.left().total_cmp(&right.left()));
    assert!(
        borders.len() >= 2,
        "workspace tab borders not found: {borders:?}"
    );

    let delta = (borders[0].center().y - borders[1].center().y).abs();

    assert!(
        delta <= 0.5,
        "workspace tab parent borders must share vertical center: {:?} vs {:?}",
        borders[0],
        borders[1]
    );
}

#[test]
fn workspace_tab_icon_and_title_are_adjacent() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_workspace_tab_icon_gap");
    std::fs::write(workspace.join("a.md"), "# A").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let title_rect = topmost_label_rect(&harness, &workspace_name(&workspace));
    let icon_rect = leading_icon_rect_for_label(&harness, &workspace_name(&workspace));
    let gap = title_rect.left() - icon_rect.right();

    assert!(
        (3.0..=6.0).contains(&gap),
        "workspace tab icon and title must use the intended 4px gap, got {gap}: {icon_rect:?} vs {title_rect:?}"
    );
}

#[test]
fn workspace_tab_close_stays_at_right_edge() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_workspace_tab_close_right");
    std::fs::write(workspace.join("a.md"), "# A").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let title_rect = topmost_label_rect(&harness, &workspace_name(&workspace));
    let border = workspace_tab_border_rects(&harness)
        .into_iter()
        .find(|rect| rect.contains(title_rect.center()))
        .expect("workspace tab border for title");
    harness.hover_at(border.center());
    harness.run_steps(2);

    let title_rect = topmost_label_rect(&harness, &workspace_name(&workspace));
    let close_rect = trailing_control_rect_for_label(&harness, &workspace_name(&workspace));
    let border = workspace_tab_border_rects(&harness)
        .into_iter()
        .find(|rect| rect.contains(title_rect.center()))
        .expect("workspace tab border for title");
    let right_gap = border.right() - close_rect.right();
    let title_close_gap = close_rect.left() - title_rect.right();

    assert!(
        (0.0..=2.0).contains(&right_gap),
        "workspace close control must stay at the right edge, got {right_gap}: {border:?} vs {close_rect:?}"
    );
    assert!(
        title_close_gap >= 8.0,
        "workspace close control must not be part of centered title group, got {title_close_gap}: {title_rect:?} vs {close_rect:?}"
    );
}

#[test]
fn workspace_tab_close_button_closes_hovered_tab() {
    let mut harness = setup_harness();
    harness.step();

    let first_workspace = fresh_temp_dir("katana_workspace_tab_close_click_a");
    let second_workspace = fresh_temp_dir("katana_workspace_tab_close_click_b");
    std::fs::write(first_workspace.join("a.md"), "# A").unwrap();
    std::fs::write(second_workspace.join("b.md"), "# B").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(first_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(second_workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let first_name = workspace_name(&first_workspace);
    let first_title = topmost_label_rect(&harness, &first_name);
    let first_border = workspace_tab_border_rects(&harness)
        .into_iter()
        .find(|rect| rect.contains(first_title.center()))
        .expect("first workspace tab border");
    harness.hover_at(first_border.center());
    harness.run_steps(3);
    click_trailing_control_for_label(&mut harness, &first_name);
    harness.run_steps(10);

    let first_path = first_workspace.display().to_string();
    let open_tabs = &harness
        .state_mut()
        .app_state_mut()
        .global_workspace
        .state()
        .open_workspace_tabs;
    assert!(
        !open_tabs.contains(&first_path),
        "workspace tab close button must remove the hovered workspace tab: {open_tabs:?}"
    );
}
