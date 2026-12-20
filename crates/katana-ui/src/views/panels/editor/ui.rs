use crate::app_state::{AppAction, ScrollSource};
use crate::shell::SCROLL_SYNC_DEAD_ZONE;
use eframe::egui;

use katana_core::editor::EditorWidget;

use super::types;
use super::types::{EditorColors, EditorLogicOps};
pub(crate) struct EditorContent<'a> {
    pub document: Option<&'a katana_core::document::Document>,
    pub workspace_root: Option<&'a std::path::Path>,
    pub scroll: &'a mut crate::app_state::ScrollState,
    pub action: &'a mut AppAction,
    pub sync_scroll: bool,
    pub doc_search_matches: &'a [std::ops::Range<usize>],
    pub doc_search_active_index: usize,
    /// Output: receives the cursor range reported by `TextEdit` this frame.
    pub cursor_range_out: &'a mut Option<egui::text::CCursorRange>,
    /// Input: if set, the `TextEdit` cursor is programmatically moved to this
    /// char-index range on this frame (used after an authoring transform).
    pub pending_cursor: Option<(usize, usize)>,
    pub diagnostics: &'a [katana_markdown_linter::rules::markdown::MarkdownDiagnostic],
}
impl<'a> EditorContent<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        document: Option<&'a katana_core::document::Document>,
        workspace_root: Option<&'a std::path::Path>,
        scroll: &'a mut crate::app_state::ScrollState,
        action: &'a mut AppAction,
        sync_scroll: bool,
        doc_search_matches: &'a [std::ops::Range<usize>],
        doc_search_active_index: usize,
        cursor_range_out: &'a mut Option<egui::text::CCursorRange>,
        pending_cursor: Option<(usize, usize)>,
        diagnostics: &'a [katana_markdown_linter::rules::markdown::MarkdownDiagnostic],
    ) -> Self {
        Self {
            document,
            workspace_root,
            scroll,
            action,
            sync_scroll,
            doc_search_matches,
            doc_search_active_index,
            cursor_range_out,
            pending_cursor,
            diagnostics,
        }
    }
    pub fn show(mut self, ui: &mut egui::Ui) {
        let editor_font_size = Self::font_size(ui);
        let Some(doc) = self.document else {
            return;
        };
        let mut buffer = doc.buffer.clone();
        let colors = EditorLogicOps::resolve_editor_colors(ui);
        let (scroll_area, consuming_preview) = self.scroll_area();
        let output = egui::Frame::NONE.fill(colors.0).show(ui, |ui| {
            Self::apply_colors(ui, colors);
            scroll_area.show(ui, |ui| {
                let response = self.render_edit(ui, doc, &mut buffer, editor_font_size, colors);
                EditorLogicOps::render_editor_padding(ui, self.scroll);
                response
            })
        });
        let (_response, anchors) = output.inner.inner.inner;
        EditorLogicOps::update_scroll_sync(
            self.scroll,
            output.inner.content_size.y,
            output.inner.inner_rect.height(),
            output.inner.state.offset().y,
            consuming_preview,
            SCROLL_SYNC_DEAD_ZONE,
            anchors,
        );
    }
    fn font_size(ui: &egui::Ui) -> f32 {
        let mut editor_widget = types::MarkdownEditorWidget::new();
        let editor_config = types::MarkdownEditorWidget::frame_config(
            ui.style().text_styles[&egui::TextStyle::Monospace].size,
            ui.visuals().dark_mode,
        );
        editor_widget.apply_config(editor_config);
        editor_widget.config().font_size
    }
    fn scroll_area(&self) -> (egui::ScrollArea, bool) {
        let scroll = &self.scroll;
        let mut scroll_area = egui::ScrollArea::vertical().id_salt("editor_scroll");
        if scroll.scroll_to_line.is_some() || scroll.toc_scroll_to_line.is_some() {
            scroll_area = scroll_area.animated(false);
        }

        let consuming_preview = self.sync_scroll
            && scroll.source == ScrollSource::Preview
            && scroll.scroll_to_line.is_none();
        if consuming_preview {
            scroll_area = scroll_area
                .vertical_scroll_offset(scroll.mapper.logical_to_editor(scroll.logical_position));
        }
        (scroll_area, consuming_preview)
    }
    fn apply_colors(ui: &mut egui::Ui, colors: EditorColors) {
        let (code_bg, code_text, code_selection, ..) = colors;
        ui.style_mut().visuals.override_text_color = Some(code_text);
        ui.style_mut().visuals.extreme_bg_color = code_bg;
        if let Some(sel) = code_selection {
            ui.style_mut().visuals.selection.bg_fill = sel;
        }
    }
}
