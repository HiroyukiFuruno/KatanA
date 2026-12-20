mod constructor;
mod markdown;

use super::types::*;
use super::{content_html_browser::show_html_browser_content, types::PreviewLogicOps};
use crate::app_state::AppAction;
use eframe::egui;

const BACK_TO_TOP_THRESHOLD: f32 = 400.0;

impl<'a> PreviewContent<'a> {
    pub fn show(mut self, ui: &mut egui::Ui) {
        /* WHY: Lock preview content to the panel's current available width so
         * intrinsic-size widgets cannot expand the parent resizable panel state. */
        let panel_width = ui.available_width();
        ui.set_min_width(panel_width);
        ui.set_max_width(panel_width);
        if self.preview.has_document_surface()
            || self.preview.has_canvas_surface()
            || self.preview.has_html_browser()
        {
            self.surface(ui);
            return;
        }
        let scroll_area = self.scroll_area(ui);
        let child_rect = Self::content_rect(ui);
        let output = ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(child_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| scroll_area.show(ui, |ui| self.markdown_frame(ui)),
        );
        let offset = output.inner.state.offset().y;
        self.update_scroll(
            offset,
            output.inner.content_size.y,
            output.inner.inner_rect.height(),
        );
        self.buttons(ui, offset);
    }
    fn content_rect(ui: &egui::Ui) -> egui::Rect {
        /* WHY: Keep the scroll area itself full-width so its scrollbar touches the
         * preview edge; width capping still happens through this fixed child rect. */
        let inner_content_width = ui.available_width();
        egui::Rect::from_min_size(
            ui.next_widget_position(),
            egui::vec2(inner_content_width, ui.available_height()),
        )
    }
    fn surface(self, ui: &mut egui::Ui) {
        let PreviewContent {
            preview,
            scroll,
            action,
            search_query,
            doc_search_active_index,
            ..
        } = self;
        if preview.has_document_surface() || preview.has_canvas_surface() {
            preview.show_content(
                ui,
                scroll.active_editor_line,
                None,
                search_query,
                doc_search_active_index,
            );
            return;
        }
        show_html_browser_content(
            preview,
            ui,
            scroll.active_editor_line,
            search_query,
            doc_search_active_index,
            action,
        );
    }
    fn forced_offset(&mut self, ui: &egui::Ui) -> Option<f32> {
        let preview = &mut *self.preview;
        /* WHY: Check for forced scroll target from Sync System or Navigation. */
        let mut forced_offset = PreviewLogicOps::compute_forced_offset(
            self.scroll_sync,
            self.scroll,
            preview,
            crate::shell::TREE_ROW_HEIGHT,
            ui.available_height(),
        );

        if preview.scroll_request == Some(0) {
            forced_offset = Some(0.0);
            preview.scroll_request = None;
        } else if let Some(idx) = preview.scroll_request
            && let Some(offset) = PreviewLogicOps::heading_scroll_offset(
                idx,
                &preview.anchor_map,
                preview.content_top_y,
            )
        {
            forced_offset = Some(offset);
            preview.scroll_request = None;
        }
        forced_offset
    }
    fn scroll_area(&mut self, ui: &egui::Ui) -> egui::ScrollArea {
        let forced_offset = self.forced_offset(ui);
        let mut scroll_area = egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .id_salt((
                "preview_scroll_area",
                self.document.map(|doc| doc.path.as_path()),
            ));

        if let Some(offset) = forced_offset {
            scroll_area = scroll_area.vertical_scroll_offset(offset);
        }
        scroll_area
    }
    fn update_scroll(&mut self, offset: f32, content_height: f32, viewport_height: f32) {
        self.preview.markdown_scroll_offset = offset;
        if self.scroll_sync {
            PreviewLogicOps::update_scroll_sync(
                self.scroll,
                self.preview,
                crate::shell::TREE_ROW_HEIGHT,
                content_height,
                viewport_height,
                offset,
            );
        }
    }
    fn buttons(&mut self, ui: &mut egui::Ui, scroll_offset: f32) {
        let show_back_to_top = scroll_offset > BACK_TO_TOP_THRESHOLD;
        PreviewLogicOps::render_floating_buttons(
            ui,
            self.document.is_some(),
            show_back_to_top,
            self.action,
            self.preview,
        );

        /* WHY: FB25 — For LinterDocs, render a "View on GitHub" button at the
         * top-right inside the preview pane (not in the toolbar). */
        if let Some(doc) = self.document {
            PreviewLogicOps::render_linter_docs_github_button(ui, &doc.path);
        }
    }
}
