use crate::app_state::AppAction;
use crate::views::top_bar::types::TopBarOps;
use eframe::egui;

pub(crate) struct TabDragHandler<'a> {
    pub src_idx: usize,
    pub ghost_center_x: f32,
    pub tab_rects: &'a [(usize, egui::Rect)],
    pub open_documents: &'a [katana_core::document::Document],
    pub tab_groups: &'a [crate::state::document::TabGroup],
}

impl<'a> TabDragHandler<'a> {
    pub fn resolve(self) -> Option<AppAction> {
        let drop_points = TopBarOps::compute_drop_points(self.tab_rects);
        let to_visual = TopBarOps::find_best_drop_index(&drop_points, self.ghost_center_x)?;
        let to_physical = self.visual_to_physical(to_visual);
        let new_group_id = self.resolve_group_at(to_visual);
        self.build_action(to_physical, new_group_id)
    }

    fn visual_to_physical(&self, to_visual: usize) -> usize {
        if to_visual < self.tab_rects.len() {
            self.tab_rects[to_visual].0
        } else {
            self.open_documents.len()
        }
    }

    fn resolve_group_at(&self, to_visual: usize) -> Option<Option<String>> {
        if to_visual == 0 || to_visual >= self.tab_rects.len() {
            return Some(None);
        }
        let prev_idx = self.tab_rects[to_visual - 1].0;
        let next_idx = self.tab_rects[to_visual].0;
        let prev_doc = self.open_documents.get(prev_idx)?;
        let next_doc = self.open_documents.get(next_idx)?;
        let prev_path = prev_doc.path.display().to_string();
        let next_path = next_doc.path.display().to_string();
        for g in self.tab_groups {
            if g.members.contains(&prev_path) && g.members.contains(&next_path) {
                return Some(Some(g.id.clone()));
            }
        }
        Some(None)
    }

    fn build_action(
        &self,
        to_physical: usize,
        mut new_group_id: Option<Option<String>>,
    ) -> Option<AppAction> {
        use crate::state::document::VirtualPathExt;
        let src_path = &self.open_documents[self.src_idx].path;
        if src_path.is_virtual_path() {
            new_group_id = Some(None);
        }

        let src = self.src_idx;
        if src != to_physical && src + 1 != to_physical {
            return Some(AppAction::ReorderDocument {
                from: src,
                to: to_physical,
                new_group_id,
            });
        }
        self.maybe_group_change_action(new_group_id)
    }

    fn maybe_group_change_action(&self, new_group_id: Option<Option<String>>) -> Option<AppAction> {
        let src = self.src_idx;
        let path_str = self.open_documents[src].path.display().to_string();
        match &new_group_id {
            Some(Some(g_id)) => {
                if !self.is_member_of_group(g_id, &path_str) {
                    Some(AppAction::ReorderDocument {
                        from: src,
                        to: src,
                        new_group_id,
                    })
                } else {
                    None
                }
            }
            Some(None) => {
                if self.is_member_of_any_group(&path_str) {
                    Some(AppAction::ReorderDocument {
                        from: src,
                        to: src,
                        new_group_id,
                    })
                } else {
                    None
                }
            }
            None => None,
        }
    }

    fn is_member_of_group(&self, group_id: &str, path: &str) -> bool {
        self.tab_groups
            .iter()
            .find(|group| group.id == group_id)
            .is_some_and(|group| group.members.iter().any(|member| member == path))
    }

    fn is_member_of_any_group(&self, path: &str) -> bool {
        self.tab_groups
            .iter()
            .any(|group| group.members.iter().any(|member| member == path))
    }
}
