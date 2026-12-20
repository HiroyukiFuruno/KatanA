use super::diagnostics_hover::DiagnosticsHoverOps;
use super::types::EditorLogicOps;
use eframe::egui;
use katana_markdown_linter::rules::markdown::DiagnosticSeverity;

type Diagnostic = katana_markdown_linter::rules::markdown::MarkdownDiagnostic;
struct SquigglyContext<'a> {
    ui: &'a mut egui::Ui,
    galley: &'a std::sync::Arc<egui::Galley>,
    response_rect: &'a egui::Rect,
    match_start: egui::text::CCursor,
    match_end: egui::text::CCursor,
    start_row: usize,
    end_row: usize,
    color: egui::Color32,
    diag: &'a Diagnostic,
    content: &'a str,
    action: &'a mut crate::app_state::AppAction,
    all_diagnostics: &'a [Diagnostic],
}
pub(crate) struct EditorDiagnostics;

impl EditorDiagnostics {
    pub(crate) fn render_diagnostics(
        ui: &mut egui::Ui,
        buffer: &str,
        galley: &std::sync::Arc<egui::Galley>,
        response_rect: &egui::Rect,
        diagnostics: &[Diagnostic],
        action: &mut crate::app_state::AppAction,
    ) -> bool {
        let mut hovered = false;
        for diag in diagnostics {
            hovered |= Self::render_diagnostic(
                ui,
                buffer,
                galley,
                response_rect,
                diag,
                action,
                diagnostics,
            );
        }
        hovered
    }

    fn render_diagnostic(
        ui: &mut egui::Ui,
        buffer: &str,
        galley: &std::sync::Arc<egui::Galley>,
        response_rect: &egui::Rect,
        diag: &Diagnostic,
        action: &mut crate::app_state::AppAction,
        diagnostics: &[Diagnostic],
    ) -> bool {
        let Some((start, end)) = Self::diagnostic_char_range(buffer, diag) else {
            return false;
        };
        let start = Self::cursor(start);
        let end = Self::cursor(end);
        let color = Self::diagnostic_color(ui, diag);
        let start_row = galley.layout_from_cursor(start).row;
        let end_row = galley.layout_from_cursor(end).row;
        Self::paint_squiggly(SquigglyContext {
            ui,
            galley,
            response_rect,
            match_start: start,
            match_end: end,
            start_row,
            end_row,
            color,
            diag,
            content: buffer,
            action,
            all_diagnostics: diagnostics,
        })
    }

    fn cursor(index: usize) -> egui::text::CCursor {
        egui::text::CCursor {
            index: egui::text::CharIndex(index),
            prefer_next_row: false,
        }
    }
    fn diagnostic_char_range(buffer: &str, diag: &Diagnostic) -> Option<(usize, usize)> {
        diag.official_meta.as_ref()?;
        let start = EditorLogicOps::line_col_to_char_index(
            buffer,
            diag.range.start_line.saturating_sub(1),
            diag.range.start_column.saturating_sub(1),
        )?;
        let end = EditorLogicOps::line_col_to_char_index(
            buffer,
            diag.range.end_line.saturating_sub(1),
            diag.range.end_column.saturating_sub(1),
        )?;
        Some((start, end))
    }

    fn diagnostic_color(ui: &egui::Ui, diag: &Diagnostic) -> egui::Color32 {
        match diag.severity {
            DiagnosticSeverity::Error => ui.visuals().error_fg_color,
            DiagnosticSeverity::Warning => ui.visuals().warn_fg_color,
            DiagnosticSeverity::Info => ui.visuals().text_color(),
        }
    }

    fn paint_squiggly(mut ctx: SquigglyContext<'_>) -> bool {
        let mut hovered = false;
        for row_idx in ctx.start_row..=ctx.end_row {
            let Some(placed_row) = ctx.galley.rows.get(row_idx) else {
                continue;
            };
            hovered |= Self::paint_squiggly_row(&mut ctx, row_idx, placed_row.rect());
        }
        hovered
    }

    fn paint_squiggly_row(
        ctx: &mut SquigglyContext<'_>,
        row_idx: usize,
        row_rect: egui::Rect,
    ) -> bool {
        let (left, right) = Self::row_x_bounds(ctx, row_idx, row_rect);
        let origin = ctx.response_rect.min;
        let min_x = origin.x + left;
        let max_x = origin.x + right;
        if max_x > min_x {
            DiagnosticsHoverOps::draw_wave(
                ctx.ui,
                min_x,
                max_x,
                origin.y + row_rect.bottom() - 1.0,
                ctx.color,
            );
            let hover_rect = egui::Rect::from_min_max(
                egui::pos2(min_x, origin.y + row_rect.top()),
                egui::pos2(max_x, origin.y + row_rect.bottom()),
            );
            return Self::hover(ctx, hover_rect);
        }
        false
    }

    fn hover(ctx: &mut SquigglyContext<'_>, hover_rect: egui::Rect) -> bool {
        let id = ctx.ui.id().with((
            "diag_hover",
            &ctx.diag.rule_id,
            ctx.diag.range.start_line,
            ctx.diag.range.start_column,
        ));
        let resp = ctx.ui.interact(hover_rect, id, egui::Sense::hover());
        let hovered = resp.hovered();
        resp.on_hover_ui(|ui| {
            if let Some(meta) = ctx.diag.official_meta.as_ref() {
                DiagnosticsHoverOps::show_hover_ui(
                    ui,
                    ctx.diag,
                    meta,
                    ctx.all_diagnostics,
                    ctx.content,
                    ctx.action,
                );
            }
        });
        hovered
    }

    fn row_x_bounds(ctx: &SquigglyContext<'_>, row: usize, rect: egui::Rect) -> (f32, f32) {
        let left = if row == ctx.start_row {
            ctx.galley.pos_from_cursor(ctx.match_start).min.x
        } else {
            rect.left()
        };
        let right = if row == ctx.end_row {
            ctx.galley.pos_from_cursor(ctx.match_end).max.x.max(0.0)
        } else {
            rect.right()
        };
        (left.max(0.0), right)
    }
}
