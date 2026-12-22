use super::*;

#[test]
fn document_tab_content_uses_readable_padding() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_padding");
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

    hover_document_tab(&mut harness, "README.md");
    let title_rect = topmost_label_rect(&harness, "README.md");
    let close_rect = trailing_control_rect_for_label(&harness, "README.md");
    let border = document_tab_border(&harness, "README.md");
    let left_padding = title_rect.left() - border.left();
    let title_close_gap = close_rect.left() - title_rect.right();
    let right_padding = border.right() - close_rect.right();

    assert!(
        close_rect.width() <= 28.0,
        "document tab close control must use compact icon width, got {}: {close_rect:?}",
        close_rect.width()
    );
    assert!(
        (6.0..=10.0).contains(&left_padding),
        "document tab title must keep readable left padding, got {left_padding}: {border:?} vs {title_rect:?}"
    );
    assert!(
        (3.5..=14.0).contains(&title_close_gap),
        "document tab title and close icon must not touch or drift apart, got {title_close_gap}: {title_rect:?} vs {close_rect:?}"
    );
    assert!(
        (1.5..=2.5).contains(&right_padding),
        "document tab close control must keep the symmetric 2px right margin, got {right_padding}: {border:?} vs {close_rect:?}"
    );
}

#[test]
fn short_document_tab_title_is_not_truncated() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_short_title");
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

    let title_rect = topmost_label_rect(&harness, "README.md");
    let border = document_tab_border(&harness, "README.md");

    assert!(
        title_rect.width() >= 70.0,
        "short document tab title must not be ellipsized: {title_rect:?}"
    );
    assert!(
        border.width() <= 150.0,
        "short document tab must keep the original compact width: {border:?}"
    );
}

#[test]
fn document_tab_title_and_close_share_vertical_center() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_content_center");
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

    hover_document_tab(&mut harness, "README.md");
    let title_rect = topmost_label_rect(&harness, "README.md");
    let close_rect = trailing_control_rect_for_label(&harness, "README.md");
    let border = document_tab_border(&harness, "README.md");
    let title_delta = (title_rect.center().y - border.center().y).abs();
    let close_delta = (close_rect.center().y - border.center().y).abs();

    assert!(
        title_delta <= 0.5,
        "document tab title must share vertical center with parent border: {border:?} vs {title_rect:?}"
    );
    assert!(
        close_delta <= 0.5,
        "document tab close icon must share vertical center with parent border: {border:?} vs {close_rect:?}"
    );
}

#[test]
fn document_tab_parent_borders_are_adjacent_without_gap() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_adjacency");
    let readme = workspace.join("README.md");
    let sample = workspace.join("sample.md");
    std::fs::write(&readme, "# README").unwrap();
    std::fs::write(&sample, "# Sample").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenMultipleDocuments(vec![readme, sample]));
    harness.run_steps(20);

    let readme_border = document_tab_border(&harness, "README.md");
    let sample_border = document_tab_border(&harness, "sample.md");
    let delta = (readme_border.right() - sample_border.left()).abs();

    assert!(
        delta <= 0.5,
        "document tab parent borders must be directly adjacent without visual gap: {readme_border:?} vs {sample_border:?}"
    );
}

#[test]
fn document_tab_parent_borders_share_the_same_vertical_center() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_center");
    let readme = workspace.join("README.md");
    let sample = workspace.join("sample.md");
    std::fs::write(&readme, "# README").unwrap();
    std::fs::write(&sample, "# Sample").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenMultipleDocuments(vec![readme, sample]));
    harness.run_steps(20);

    let readme_border = document_tab_border(&harness, "README.md");
    let sample_border = document_tab_border(&harness, "sample.md");
    let delta = (readme_border.center().y - sample_border.center().y).abs();

    assert!(
        delta <= 0.5,
        "document tab parent borders must share vertical center: {readme_border:?} vs {sample_border:?}"
    );
}
