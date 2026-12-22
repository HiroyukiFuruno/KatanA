use super::*;

#[test]
fn breadcrumb_first_segment_keeps_left_padding() {
    let mut harness = setup_harness();
    harness.step();
    harness.state_mut().app_state_mut().layout.show_explorer = false;

    let workspace = fresh_temp_dir("katana_breadcrumb_left_padding");
    let nested_dir = workspace.join("docs").join("nested");
    std::fs::create_dir_all(&nested_dir).unwrap();
    let readme = nested_dir.join("README.md");
    std::fs::write(&readme, "# README").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::SelectDocument(readme));
    harness.run_steps(20);

    let document_border = document_tab_border(&harness, "README.md");
    let first_segment = topmost_label_rect(&harness, "docs");
    let left_padding = first_segment.left() - document_border.left();

    assert!(
        left_padding >= 6.0,
        "breadcrumb first segment must not be flush with the content edge, got {left_padding}: {document_border:?} vs {first_segment:?}"
    );
}

#[test]
fn breadcrumb_hover_does_not_paint_button_background() {
    let mut harness = setup_harness();
    harness.step();
    harness.state_mut().app_state_mut().layout.show_explorer = false;

    let workspace = fresh_temp_dir("katana_breadcrumb_no_bg");
    let nested_dir = workspace.join("docs").join("nested");
    std::fs::create_dir_all(&nested_dir).unwrap();
    let readme = nested_dir.join("README.md");
    std::fs::write(&readme, "# README").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::SelectDocument(readme));
    harness.run_steps(20);

    let first_segment = topmost_label_rect(&harness, "docs");
    harness.hover_at(first_segment.center());
    harness.run_steps(3);
    let first_segment = topmost_label_rect(&harness, "docs");
    let tight_background = flatten_clipped_shapes(&harness.output().shapes)
        .into_iter()
        .any(|shape| match shape {
            egui::epaint::Shape::Rect(rect_shape) => {
                rect_shape.fill.a() > 0
                    && rect_shape.rect.contains(first_segment.center())
                    && rect_shape.rect.width() <= first_segment.width() + 24.0
                    && rect_shape.rect.height() <= first_segment.height() + 16.0
            }
            _ => false,
        });

    assert!(
        !tight_background,
        "breadcrumb segment must not paint a button background on hover: {first_segment:?}"
    );
}
