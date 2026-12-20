use super::super::{decorations, diagnostics_ui, line_numbers};
use super::{EditorColors, EditorContent, LINE_NUMBER_MARGIN};
use eframe::egui;
use egui::text_edit::TextEditOutput;
impl EditorContent<'_> {
    pub(super) fn decorate(
        &mut self,
        ui: &mut egui::Ui,
        buffer: &str,
        output: &TextEditOutput,
        ln_rect: egui::Rect,
        colors: EditorColors,
    ) -> bool {
        let (_, _, _, current_line_bg, hover_line_bg, ln_text, ln_active_text) = colors;
        let current_cursor_y = self.cursor_line(ui, buffer, output, ln_rect, current_line_bg);
        self.highlights(ui, buffer, output, ln_rect, hover_line_bg);
        let diagnostic_hovered = self.diagnostics_hovered(ui, buffer, output);
        const PAD_RIGHT: f32 = 8.0;
        let line_diagnostic_hovered = line_numbers::EditorLineNumbers::render(
            ui,
            line_numbers::LineNumberParams {
                galley: &output.galley,
                response_rect: &output.response.rect,
                content: buffer,
                ln_rect: &ln_rect,
                scroll: self.scroll,
                current_cursor_y,
                ln_text,
                ln_active_text,
                left_margin: LINE_NUMBER_MARGIN,
                line_number_pad_right: PAD_RIGHT,
                diagnostics: self.diagnostics,
                action: self.action,
            },
        );
        diagnostic_hovered || line_diagnostic_hovered
    }
    fn diagnostics_hovered(
        &mut self,
        ui: &mut egui::Ui,
        buffer: &str,
        output: &TextEditOutput,
    ) -> bool {
        diagnostics_ui::EditorDiagnostics::render_diagnostics(
            ui,
            buffer,
            &output.galley,
            &output.response.rect,
            self.diagnostics,
            self.action,
        )
    }
    fn cursor_line(
        &mut self,
        ui: &mut egui::Ui,
        buffer: &str,
        output: &TextEditOutput,
        ln_rect: egui::Rect,
        current_line_bg: Option<egui::Color32>,
    ) -> Option<f32> {
        decorations::EditorDecorations::render_cursor_line(
            ui,
            decorations::CursorLineParams {
                buffer,
                galley: &output.galley,
                cursor_range: output.cursor_range,
                scroll: self.scroll,
                ln_rect: &ln_rect,
                response_rect: &output.response.rect,
                current_line_bg,
            },
        )
    }
    fn highlights(
        &mut self,
        ui: &mut egui::Ui,
        buffer: &str,
        output: &TextEditOutput,
        ln_rect: egui::Rect,
        hover_line_bg: Option<egui::Color32>,
    ) {
        decorations::EditorDecorations::render_hovered_lines(
            ui,
            buffer,
            &output.galley,
            self.scroll,
            &ln_rect,
            &output.response.rect,
            hover_line_bg,
        );
        decorations::EditorDecorations::render_search_matches(
            ui,
            &output.galley,
            &output.response.rect,
            self.doc_search_matches,
            self.doc_search_active_index,
        );
    }
}
