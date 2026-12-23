use super::*;
use eframe::egui;

fn make_rects(positions: &[(f32, f32)]) -> Vec<(usize, egui::Rect)> {
    const TAB_HEIGHT: f32 = 20.0;
    positions
        .iter()
        .enumerate()
        .map(|(i, (left, right))| {
            (
                i,
                egui::Rect::from_min_max(egui::pos2(*left, 0.0), egui::pos2(*right, TAB_HEIGHT)),
            )
        })
        .collect()
}

#[test]
fn compute_drop_points_empty() {
    assert!(TopBarOps::compute_drop_points(&[]).is_empty());
}

#[test]
fn compute_drop_points_single_tab() {
    let rects = make_rects(&[(10.0, 100.0)]);
    let points = TopBarOps::compute_drop_points(&rects);
    assert_eq!(points.len(), 2);
    assert_eq!(points[0], (0, 10.0));
    assert_eq!(points[1], (1, 100.0));
}

#[test]
fn compute_drop_points_two_tabs() {
    let rects = make_rects(&[(10.0, 100.0), (110.0, 200.0)]);
    let points = TopBarOps::compute_drop_points(&rects);
    assert_eq!(points.len(), 3);
    assert_eq!(points[0], (0, 10.0));
    assert_eq!(points[1], (1, 105.0));
    assert_eq!(points[2], (2, 200.0));
}

#[test]
fn compute_drop_points_adjacent_tabs() {
    let rects = make_rects(&[(10.0, 100.0), (100.0, 200.0)]);
    let points = TopBarOps::compute_drop_points(&rects);
    assert_eq!(points, vec![(0, 10.0), (1, 100.0), (2, 200.0)]);
}

#[test]
fn find_best_drop_index_nearest() {
    let points = vec![(0, 10.0), (1, 105.0), (2, 200.0)];
    assert_eq!(TopBarOps::find_best_drop_index(&points, 50.0), Some(0));
    assert_eq!(TopBarOps::find_best_drop_index(&points, 110.0), Some(1));
    assert_eq!(TopBarOps::find_best_drop_index(&points, 190.0), Some(2));
}

#[test]
fn find_best_drop_index_empty() {
    assert_eq!(TopBarOps::find_best_drop_index(&[], 50.0), None);
}

#[test]
fn resolve_drag_drop_same_position_no_action() {
    let rects = make_rects(&[(10.0, 100.0), (110.0, 200.0)]);
    assert!(TopBarOps::resolve_drag_drop(0, 30.0, &rects).is_none());
}

#[test]
fn resolve_drag_drop_adjacent_no_action() {
    let rects = make_rects(&[(10.0, 100.0), (110.0, 200.0)]);
    assert!(TopBarOps::resolve_drag_drop(0, 105.0, &rects).is_none());
}

#[test]
fn resolve_drag_drop_reorder_action() {
    let rects = make_rects(&[(10.0, 100.0), (110.0, 200.0), (210.0, 300.0)]);
    assert_eq!(
        TopBarOps::resolve_drag_drop(0, 260.0, &rects),
        Some(AppAction::ReorderDocument {
            from: 0,
            to: 3,
            new_group_id: None
        })
    );
}

#[test]
fn tab_display_title_normal() {
    let title = TopBarOps::tab_display_title("readme.md", false, false, false, false);
    assert_eq!(title, "readme.md");
}

#[test]
fn tab_display_title_dirty() {
    let title = TopBarOps::tab_display_title("readme.md", false, false, true, true);
    assert_eq!(title, "readme.md *");
}

#[test]
fn tab_display_title_dirty_indicator_hidden() {
    let title = TopBarOps::tab_display_title("readme.md", false, false, true, false);
    assert_eq!(title, "readme.md");
}

#[test]
fn tab_display_title_dirty_indicator_visible() {
    let title = TopBarOps::tab_display_title("readme.md", false, false, true, true);
    assert_eq!(title, "readme.md *");
}

#[test]
fn tab_display_title_changelog() {
    let title = TopBarOps::tab_display_title("ChangeLog", true, false, false, false);
    assert_eq!(title, "ChangeLog");
}
