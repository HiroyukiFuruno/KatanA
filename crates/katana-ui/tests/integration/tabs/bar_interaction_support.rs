use super::*;

pub(super) fn hover_document_tab(
    harness: &mut egui_kittest::Harness<'_, katana_ui::shell::KatanaApp>,
    label: &str,
) -> egui::Rect {
    let border = document_tab_border(harness, label);
    harness.hover_at(border.center());
    harness.run_steps(3);
    document_tab_border(harness, label)
}

pub(super) fn workspace_tab_border_for_label(
    harness: &egui_kittest::Harness<'_, katana_ui::shell::KatanaApp>,
    label: &str,
) -> egui::Rect {
    let title = topmost_label_rect(harness, label);
    workspace_tab_border_rects(harness)
        .into_iter()
        .find(|rect| rect.contains(title.center()))
        .unwrap_or_else(|| panic!("workspace tab border not found for {label}: {title:?}"))
}

pub(super) fn workspace_drop_indicator_visible(
    harness: &egui_kittest::Harness<'_, katana_ui::shell::KatanaApp>,
    row_rect: egui::Rect,
) -> bool {
    flatten_clipped_shapes(&harness.output().shapes)
        .into_iter()
        .any(|shape| match shape {
            egui::epaint::Shape::LineSegment { points, stroke } => {
                let is_vertical = (points[0].x - points[1].x).abs() <= 0.5;
                let y_min = points[0].y.min(points[1].y);
                let y_max = points[0].y.max(points[1].y);
                is_vertical
                    && stroke.width >= 2.0
                    && y_min <= row_rect.top() + 1.0
                    && y_max >= row_rect.bottom() - 1.0
            }
            _ => false,
        })
}

pub(super) fn click_trailing_control_for_label(
    harness: &mut egui_kittest::Harness<'_, katana_ui::shell::KatanaApp>,
    label: &str,
) {
    let close_rect = trailing_control_rect_for_label(harness, label);
    let Some(node) = harness
        .query_all_by_role(egui::accesskit::Role::Button)
        .find(|node| close_rect.contains(node.rect().center()))
    else {
        panic!("close button node not found for {label}: {close_rect:?}");
    };
    node.click();
}

pub(super) fn open_many_document_tabs(
    harness: &mut egui_kittest::Harness<'static, katana_ui::shell::KatanaApp>,
    prefix: &str,
    count: usize,
) -> Vec<String> {
    let workspace = fresh_temp_dir(prefix);
    let mut paths = Vec::new();
    let mut names = Vec::new();
    for index in 0..count {
        let name = format!("file_{index:02}.md");
        let path = workspace.join(&name);
        std::fs::write(&path, format!("# File {index}")).unwrap();
        paths.push(path);
        names.push(name);
    }

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace));
    wait_for_workspace_load(harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenMultipleDocuments(paths));
    harness.run_steps(count + 30);
    names
}

pub(super) fn assert_document_tab_visible(
    harness: &egui_kittest::Harness<'_, katana_ui::shell::KatanaApp>,
    label: &str,
) {
    let border = document_tab_border(harness, label);
    assert!(
        border.left() >= 0.0 && border.right() <= TAB_VISIBLE_RIGHT_LIMIT,
        "active document tab must be scrolled into the visible tab strip: {label} {border:?}"
    );
}
