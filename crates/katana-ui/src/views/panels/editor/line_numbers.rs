use eframe::egui;

pub(crate) struct EditorLineNumbers;

pub(crate) struct LineNumberParams<'a> {
    pub galley: &'a std::sync::Arc<egui::Galley>,
    pub response_rect: &'a egui::Rect,
    pub content: &'a str,
    pub ln_rect: &'a egui::Rect,
    pub scroll: &'a mut crate::app_state::ScrollState,
    pub current_cursor_y: Option<f32>,
    pub ln_text: Option<egui::Color32>,
    pub ln_active_text: Option<egui::Color32>,
    pub left_margin: f32,
    pub line_number_pad_right: f32,
    pub diagnostics: &'a [katana_markdown_linter::rules::markdown::MarkdownDiagnostic],
    pub action: &'a mut crate::app_state::AppAction,
}

struct RowRenderParams {
    p: usize,
    top_y: f32,
    y: f32,
    row_height: f32,
}

impl EditorLineNumbers {
    pub(crate) fn render(ui: &mut egui::Ui, mut params: LineNumberParams<'_>) -> bool {
        let clip_rect = ui.clip_rect().expand(100.0);
        let mut p = 0;
        let mut is_start_of_para = true;
        let mut diagnostic_hovered = false;

        for row in &params.galley.rows {
            let row_rect = row.rect();
            let top_y = row_rect.min.y;
            let y = params.response_rect.min.y + top_y;
            let is_visible = is_start_of_para
                && y <= clip_rect.max.y
                && (y + row_rect.height()) >= clip_rect.min.y;

            if is_visible {
                diagnostic_hovered |=
                    Self::render_visible_row(ui, p, top_y, y, row_rect.height(), &mut params);
            }

            is_start_of_para = row.ends_with_newline;
            if row.ends_with_newline {
                p += 1;
            }
        }
        diagnostic_hovered
    }

    fn render_visible_row(
        ui: &mut egui::Ui,
        p: usize,
        top_y: f32,
        y: f32,
        row_height: f32,
        params: &mut LineNumberParams<'_>,
    ) -> bool {
        let diagnostic_hovered = super::row_diagnostics::RowDiagnosticsRenderer::render(
            ui,
            super::row_diagnostics::RowDiagnosticsParams {
                diagnostics: params.diagnostics,
                line_index: p,
                y,
                ln_rect: params.ln_rect,
                row_height,
                content: params.content,
                action: &mut *params.action,
            },
        );
        Self::render_row_number(
            ui,
            RowRenderParams {
                p,
                top_y,
                y,
                row_height,
            },
            params,
        );
        diagnostic_hovered
    }
    fn render_row_number(
        ui: &mut egui::Ui,
        rp: RowRenderParams,
        params: &mut LineNumberParams<'_>,
    ) {
        let RowRenderParams {
            p,
            top_y,
            y,
            row_height,
        } = rp;
        let is_current = params.current_cursor_y == Some(top_y);
        let text = format!("{}", p + 1);
        let color = Self::line_number_color(ui, is_current, params.ln_text, params.ln_active_text);
        let font_id = egui::TextStyle::Monospace.resolve(ui.style());
        let label_rect = Self::row_number_label_rect(
            params.ln_rect,
            y,
            row_height,
            params.left_margin,
            params.line_number_pad_right,
        );
        let mut text_rt = egui::RichText::new(text).color(color).font(font_id);
        if is_current {
            text_rt = text_rt.strong();
        }

        let tight_rect = Self::measure_number(ui, label_rect, &text_rt);
        Self::number_response(ui, label_rect, p, params);
        ui.put(tight_rect, egui::Label::new(text_rt).selectable(false));
    }

    fn number_response(
        ui: &mut egui::Ui,
        label_rect: egui::Rect,
        p: usize,
        params: &mut LineNumberParams<'_>,
    ) {
        let resp = ui.interact(label_rect, ui.id().with(p), egui::Sense::click());
        if resp.clicked() {
            params.scroll.scroll_to_line = Some(p);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    fn measure_number(
        ui: &mut egui::Ui,
        label_rect: egui::Rect,
        text_rt: &egui::RichText,
    ) -> egui::Rect {
        let label_for_measuring = egui::Label::new(text_rt.clone()).selectable(false);
        let galley_ln = label_for_measuring.layout_in_ui(ui);
        let offset_x = (label_rect.width() - galley_ln.1.rect.width()).max(0.0);
        egui::Rect::from_min_size(
            label_rect.min + egui::vec2(offset_x, 0.0),
            galley_ln.1.rect.size(),
        )
    }
    fn line_number_color(
        ui: &egui::Ui,
        is_current: bool,
        ln_text: Option<egui::Color32>,
        ln_active_text: Option<egui::Color32>,
    ) -> egui::Color32 {
        if is_current {
            return ln_active_text.unwrap_or_else(|| ui.visuals().text_color());
        }
        const LINE_NUMBER_INACTIVE_ALPHA: f32 = 0.3;
        ln_text.unwrap_or_else(|| {
            ui.visuals()
                .text_color()
                .linear_multiply(LINE_NUMBER_INACTIVE_ALPHA)
        })
    }

    fn row_number_label_rect(
        ln_rect: &egui::Rect,
        y: f32,
        row_height: f32,
        left_margin: f32,
        line_number_pad_right: f32,
    ) -> egui::Rect {
        let gutter_width = super::row_diagnostics::ACTION_ICON_GUTTER_WIDTH;
        let label_width = (left_margin - line_number_pad_right - gutter_width).max(0.0);
        egui::Rect::from_min_size(
            egui::pos2(ln_rect.min.x + gutter_width, y),
            egui::vec2(label_width, row_height),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_number_hit_rect_does_not_cover_diagnostic_icon_gutter() {
        let ln_rect = egui::Rect::from_min_size(egui::pos2(100.0, 0.0), egui::vec2(52.0, 0.0));

        let actual = EditorLineNumbers::row_number_label_rect(&ln_rect, 20.0, 18.0, 52.0, 8.0);

        assert_eq!(
            actual.left(),
            ln_rect.min.x + crate::views::panels::editor::row_diagnostics::ACTION_ICON_GUTTER_WIDTH
        );
    }
}
