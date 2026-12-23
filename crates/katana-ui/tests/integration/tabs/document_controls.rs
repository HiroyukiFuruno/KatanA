use super::*;

#[test]
fn document_tab_border_wraps_title_and_close_without_extra_width() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_border");
    let readme = workspace.join("README.md");
    let sample = workspace.join("sample.md");
    std::fs::write(&readme, "# README").unwrap();
    std::fs::write(&sample, "# Sample").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenMultipleDocuments(vec![readme, sample]));
    harness.run_steps(20);

    hover_document_tab(&mut harness, "README.md");
    let title_rect = topmost_label_rect(&harness, "README.md");
    let close_rect = trailing_control_rect_for_label(&harness, "README.md");
    let border = matching_border_rect(&harness, title_rect)
        .unwrap_or_else(|| panic!("document tab parent border not found for {title_rect:?}"));

    let left_padding = title_rect.left() - border.left();
    let right_overhang = border.right() - close_rect.right();
    assert!(
        (6.0..=10.0).contains(&left_padding),
        "document tab border must start at the title padding only, got {left_padding}: {border:?} vs {title_rect:?}"
    );
    assert!(
        (0.0..=2.0).contains(&right_overhang),
        "document tab border must end at the close control without extra width, got {right_overhang}: {border:?} vs {close_rect:?}"
    );
}

#[test]
fn document_tab_close_appears_on_hover_and_expands_width() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_hover_close");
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

    let compact_border = document_tab_border(&harness, "README.md");
    let compact_title_rect = topmost_label_rect(&harness, "README.md");
    let compact_title_right_padding = compact_border.right() - compact_title_rect.right();
    assert!(
        maybe_trailing_control_rect_for_label(&harness, "README.md").is_none(),
        "document tab close control must be hidden until hover"
    );
    assert!(
        (7.5..=8.5).contains(&compact_title_right_padding),
        "document tab title must keep symmetric right padding before hover, got {compact_title_right_padding}: {compact_border:?} vs {compact_title_rect:?}"
    );

    let expanded_border = hover_document_tab(&mut harness, "README.md");
    let close_rect = trailing_control_rect_for_label(&harness, "README.md");
    let width_delta = expanded_border.width() - compact_border.width();
    let right_margin = expanded_border.right() - close_rect.right();

    assert!(
        width_delta >= 16.0,
        "document tab must expand when hover reveals close control, got {width_delta}: {compact_border:?} -> {expanded_border:?}"
    );
    assert!(
        (1.5..=2.5).contains(&right_margin),
        "document tab close control must keep the symmetric 2px right margin, got {right_margin}: {expanded_border:?} vs {close_rect:?}"
    );
}

#[test]
fn pinned_document_tab_pin_stays_visible_without_hover() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_pinned_document_tab_pin_visible");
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
    harness
        .state_mut()
        .trigger_action(AppAction::TogglePinDocument(0));
    harness.run_steps(10);

    let pin_rect = trailing_control_rect_for_label(&harness, "README.md");
    let border = document_tab_border(&harness, "README.md");
    let right_margin = border.right() - pin_rect.right();

    assert!(
        (1.5..=2.5).contains(&right_margin),
        "pinned document tab pin must stay visible at the right edge without hover, got {right_margin}: {border:?} vs {pin_rect:?}"
    );
}
