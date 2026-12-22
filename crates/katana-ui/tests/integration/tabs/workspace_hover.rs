use super::*;

#[test]
fn workspace_tab_close_hover_does_not_paint_close_button_frame() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_workspace_tab_close_frame");
    std::fs::write(workspace.join("a.md"), "# A").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let workspace_label = workspace_name(&workspace);
    let border = workspace_tab_border_for_label(&harness, &workspace_label);
    harness.hover_at(border.center());
    harness.run_steps(3);
    let close_rect = trailing_control_rect_for_label(&harness, &workspace_label);
    harness.hover_at(close_rect.center());
    harness.run_steps(3);

    let close_button_frame = flatten_clipped_shapes(&harness.output().shapes)
        .into_iter()
        .any(|shape| match shape {
            egui::epaint::Shape::Rect(rect_shape) => {
                rect_shape.rect.contains(close_rect.center())
                    && rect_shape.rect.width() <= close_rect.width() + 4.0
                    && (rect_shape.fill.a() > 0 || rect_shape.stroke.width > 0.0)
            }
            _ => false,
        });

    assert!(
        !close_button_frame,
        "workspace tab close hover must not paint a close-button-local frame: {close_rect:?}"
    );
}

#[test]
fn workspace_tab_icon_and_title_share_vertical_center() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_workspace_tab_icon_center");
    std::fs::write(workspace.join("a.md"), "# A").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace.clone()));
    wait_for_workspace_load(&mut harness);
    harness.run_steps(10);

    let title_rect = topmost_label_rect(&harness, &workspace_name(&workspace));
    let icon_rect = leading_icon_rect_for_label(&harness, &workspace_name(&workspace));
    let offset = icon_rect.center().y - title_rect.center().y;

    assert!(
        (0.5..=1.5).contains(&offset),
        "workspace tab icon must be visually centered 1px below the title center: {icon_rect:?} vs {title_rect:?}"
    );
}
