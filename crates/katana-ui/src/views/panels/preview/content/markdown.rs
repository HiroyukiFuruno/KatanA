use super::{AppAction, PreviewContent, PreviewLogicOps, egui};
impl PreviewContent<'_> {
    pub(super) fn markdown_frame(&mut self, ui: &mut egui::Ui) {
        /* WHY: Use a Frame with explicit horizontal margin for consistent padding (12px). */
        egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(
                crate::shell_ui::PREVIEW_CONTENT_PADDING,
                0,
            ))
            .show(ui, |ui| {
                PreviewLogicOps::render_preview_top_padding(ui);
                self.markdown_content(ui);
                PreviewLogicOps::render_preview_bottom_padding(ui, self.scroll);
            });
    }
    fn markdown_content(&mut self, ui: &mut egui::Ui) {
        let preview = &mut *self.preview;
        let scroll = &mut *self.scroll;
        let is_interactive = ui.is_enabled();
        let mut hovered_lines = Vec::new();
        let hover_out = is_interactive.then_some(&mut hovered_lines);
        /* WHY: Record this to keep the actual content region distinct from window dimensions. */
        preview.markdown_viewport = Some(ui.available_rect_before_wrap().intersect(ui.clip_rect()));
        let actions = preview.show_content(
            ui,
            scroll.active_editor_line,
            hover_out,
            self.search_query.clone(),
            self.doc_search_active_index,
        );

        /* WHY: Hover synchronization is decoupled from scroll_sync.        */
        if is_interactive {
            scroll.hovered_preview_lines = hovered_lines;
        }

        self.click_navigation(ui, is_interactive);
        /* WHY: Handle embedded actions like Task List toggling. */
        if let Some((global_index, new_state)) = actions.into_iter().next() {
            *self.action = AppAction::ToggleTaskList {
                global_index,
                new_state,
            };
        }
    }
    fn click_navigation(&mut self, ui: &egui::Ui, is_interactive: bool) {
        let scroll = &mut *self.scroll;
        /* WHY: Handle clicks for Editor-to-Preview navigation. */
        if is_interactive
            && !self.preview.html_browser_is_interacting()
            && ui.rect_contains_pointer(ui.min_rect())
            && ui.input(|i| i.pointer.primary_clicked())
            && let Some(hovered) = scroll.hovered_preview_lines.first()
        {
            scroll.scroll_to_line = Some(hovered.start);
        }
    }
}
