use super::TabItem;
use eframe::egui;
impl TabItem<'_> {
    pub(super) fn render_parent_tab(
        &self,
        ui: &mut egui::Ui,
        title: &str,
        is_changelog: bool,
        is_demo: bool,
    ) -> (egui::Rect, Option<egui::Response>, egui::Response) {
        ui.push_id(format!("tab_{}", self.idx), |ui| {
            self.render_content(ui, title, is_changelog, is_demo)
        })
        .inner
    }
    fn render_content(
        &self,
        ui: &mut egui::Ui,
        title: &str,
        is_changelog: bool,
        is_demo: bool,
    ) -> (egui::Rect, Option<egui::Response>, egui::Response) {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        let close_visible = self.is_close_visible(ui);
        let tab_width = self.parent_tab_width(ui, title, is_changelog, close_visible);
        let row_height = self.parent_tab_height(ui);
        let (parent_rect, parent_response) =
            ui.allocate_exact_size(egui::vec2(tab_width, row_height), egui::Sense::hover());
        let parent_rect = self.normalize_parent_tab_rect(parent_rect);
        let close_width = Self::close_width(ui);
        let close_rect = Self::close_rect(parent_rect, close_width);
        let title_rect = Self::title_rect(parent_rect, close_rect, close_visible);
        let tab_interact = ui.interact(
            parent_rect,
            egui::Id::new("tab_interact").with(self.idx),
            Self::sense(is_demo),
        );
        let _ = self.render_title_button_at(ui, title_rect, title, is_changelog);
        let close_response = close_visible
            .then(|| self.render_close_button_at(ui, close_rect))
            .flatten();
        let tab_rect = Self::resolved_parent_tab_rect(
            parent_response.rect,
            close_response.as_ref().map(|response| response.rect),
        );
        let tab_rect = self.normalize_parent_tab_rect(tab_rect);
        (tab_rect, close_response, tab_interact)
    }

    fn title_rect(
        parent_rect: egui::Rect,
        close_rect: egui::Rect,
        close_visible: bool,
    ) -> egui::Rect {
        if close_visible {
            egui::Rect::from_min_max(
                parent_rect.min,
                egui::pos2(
                    close_rect.left() - Self::title_close_gap(),
                    parent_rect.bottom(),
                ),
            )
        } else {
            parent_rect
        }
    }
    fn sense(is_demo: bool) -> egui::Sense {
        if is_demo {
            egui::Sense::click()
        } else {
            egui::Sense::click_and_drag()
        }
    }
    pub(crate) fn resolved_parent_tab_rect(
        parent_rect: egui::Rect,
        _close_response_outer_rect: Option<egui::Rect>,
    ) -> egui::Rect {
        parent_rect
    }

    pub(super) fn normalize_parent_tab_rect(&self, rect: egui::Rect) -> egui::Rect {
        egui::Rect::from_min_size(
            egui::pos2(rect.left(), self.row_top),
            egui::vec2(rect.width(), rect.height()),
        )
    }
}
