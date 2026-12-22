use super::*;

#[test]
fn document_tab_height_stays_stable_when_close_appears() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_hover_height");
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
    let expanded_border = hover_document_tab(&mut harness, "README.md");
    let height_delta = (expanded_border.height() - compact_border.height()).abs();

    assert!(
        height_delta <= 0.5,
        "document tab hover must not expand vertical size, got {height_delta}: {compact_border:?} -> {expanded_border:?}"
    );
}

#[test]
fn document_tab_height_stays_stable_when_close_itself_is_hovered() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_close_hover_height");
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

    let compact_readme_border = document_tab_border(&harness, "README.md");
    let compact_sample_border = document_tab_border(&harness, "sample.md");
    let compact_row_top = compact_readme_border.top().min(compact_sample_border.top());
    let compact_row_bottom = compact_readme_border
        .bottom()
        .max(compact_sample_border.bottom());

    hover_document_tab(&mut harness, "README.md");
    let close_rect = trailing_control_rect_for_label(&harness, "README.md");
    harness.hover_at(close_rect.center());
    harness.run_steps(3);

    let hovered_readme_border = document_tab_border(&harness, "README.md");
    let hovered_sample_border = document_tab_border(&harness, "sample.md");
    let hovered_row_top = hovered_readme_border.top().min(hovered_sample_border.top());
    let hovered_row_bottom = hovered_readme_border
        .bottom()
        .max(hovered_sample_border.bottom());
    let row_height_delta =
        ((hovered_row_bottom - hovered_row_top) - (compact_row_bottom - compact_row_top)).abs();
    let readme_height_delta =
        (hovered_readme_border.height() - compact_readme_border.height()).abs();
    let sample_height_delta =
        (hovered_sample_border.height() - compact_sample_border.height()).abs();

    assert!(
        row_height_delta <= 0.5,
        "document tab row height must stay stable when the close icon itself is hovered, got {row_height_delta}: row {compact_row_top}..{compact_row_bottom} -> {hovered_row_top}..{hovered_row_bottom}"
    );
    assert!(
        readme_height_delta <= 0.5,
        "hovered document tab height must stay stable when its close icon is hovered, got {readme_height_delta}: {compact_readme_border:?} -> {hovered_readme_border:?}"
    );
    assert!(
        sample_height_delta <= 0.5,
        "neighbor document tab height must stay stable when another tab close icon is hovered, got {sample_height_delta}: {compact_sample_border:?} -> {hovered_sample_border:?}"
    );
}

#[test]
fn document_tab_close_hover_does_not_paint_full_height_button_frame() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_close_frame_height");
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
    let close_rect = trailing_control_rect_for_label(&harness, "README.md");
    let oversized_button_frame = flatten_clipped_shapes(&harness.output().shapes)
        .into_iter()
        .any(|shape| match shape {
            egui::epaint::Shape::Rect(rect_shape) => {
                rect_shape.rect.contains(close_rect.center())
                    && (rect_shape.fill.a() > 0 || rect_shape.stroke.width > 0.0)
                    && rect_shape.rect.width() <= close_rect.width() + 4.0
                    && rect_shape.rect.height() > 16.0
            }
            _ => false,
        });

    assert!(
        !oversized_button_frame,
        "document tab close hover must not paint a full-height button frame: {close_rect:?}"
    );
}

#[test]
fn document_tab_close_button_closes_hovered_tab() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_close_click");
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
        .trigger_action(AppAction::OpenMultipleDocuments(vec![
            readme.clone(),
            sample,
        ]));
    harness.run_steps(20);

    hover_document_tab(&mut harness, "README.md");
    click_trailing_control_for_label(&mut harness, "README.md");
    harness.run_steps(10);

    let document_names = open_document_names(&mut harness);
    assert_eq!(
        document_names,
        ["sample.md"],
        "document tab close button must remove the hovered document tab"
    );
}
