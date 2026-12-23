use super::types::*;
use crate::app_state::AppAction;

impl TopBarOps {
    /// Compute drop-point positions from tab rects.
    /// Returns Vec<(insert_idx, x_position)>.
    pub fn compute_drop_points(tab_rects: &[(usize, eframe::egui::Rect)]) -> Vec<(usize, f32)> {
        let mut drop_points = Vec::new();
        if tab_rects.is_empty() {
            return drop_points;
        }
        for i in 0..tab_rects.len() {
            if i == 0 {
                drop_points.push((0, tab_rects[i].1.left()));
            } else {
                let prev_right = tab_rects[i - 1].1.right();
                let current_left = tab_rects[i].1.left();
                drop_points.push((i, (prev_right + current_left) / 2.0));
            }
        }
        drop_points.push((tab_rects.len(), tab_rects.last().unwrap().1.right()));
        drop_points
    }

    /// Find the best drop insertion index given a ghost center x position.
    pub fn find_best_drop_index(
        drop_points: &[(usize, f32)],
        ghost_center_x: f32,
    ) -> Option<usize> {
        let mut best_dist = f32::MAX;
        let mut best_insert_idx = None;
        for (insert_idx, x) in drop_points {
            let dist = (ghost_center_x - x).abs();
            if dist < best_dist {
                best_dist = dist;
                best_insert_idx = Some(*insert_idx);
            }
        }
        best_insert_idx
    }

    /// Resolve a tab drag-drop into an AppAction (if needed).
    pub fn resolve_drag_drop(
        src_idx: usize,
        ghost_center_x: f32,
        tab_rects: &[(usize, eframe::egui::Rect)],
    ) -> Option<AppAction> {
        let drop_points = Self::compute_drop_points(tab_rects);
        if let Some(to) = Self::find_best_drop_index(&drop_points, ghost_center_x)
            && src_idx != to
            && src_idx + 1 != to
        {
            return Some(AppAction::ReorderDocument {
                from: src_idx,
                to,
                new_group_id: None,
            });
        }
        None
    }

    /// Build a tab display title from document metadata.
    pub fn tab_display_title(
        original_filename: &str,
        is_changelog: bool,
        is_demo: bool,
        is_dirty: bool,
        show_dirty_indicator: bool,
    ) -> String {
        let filename = if is_changelog {
            original_filename.to_string()
        } else if original_filename.starts_with("CHANGELOG_v") && original_filename.ends_with(".md")
        {
            let ver = original_filename
                .trim_start_matches("CHANGELOG_v")
                .trim_end_matches(".md");
            format!("{} {}", crate::i18n::I18nOps::get().menu.release_notes, ver)
        } else if is_demo {
            original_filename.trim_end_matches(".md").to_string()
        } else {
            original_filename.to_string()
        };
        let dirty_suffix = if is_dirty && show_dirty_indicator {
            " *"
        } else {
            ""
        };
        format!("{filename}{dirty_suffix}")
    }
}

#[cfg(test)]
#[path = "logic_tests.rs"]
mod tests;
