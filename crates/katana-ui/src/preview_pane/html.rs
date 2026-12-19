use eframe::egui::{self};

pub use super::types::HtmlLogicOps;

impl HtmlLogicOps {
    pub(crate) fn render_html_block(
        ui: &mut egui::Ui,
        html: &str,
        text_color: Option<egui::Color32>,
        md_file_path: &std::path::Path,
    ) {
        let ctx = ui.ctx().clone();
        trace_html_layout(ui, "callback_entry", html);

        /* WHY: Using ui.vertical ensures that the vertical space used by the HTML block */
        /* WHY: is correctly allocated in the parent UI, preventing overlap with subsequent elements. */
        let response = ui.vertical(|ui| {
            trace_html_layout(ui, "vertical_entry", html);
            const HTML_BLOCK_MARGIN_TOP_ADJUST: f32 = -7.0;
            ui.add_space(HTML_BLOCK_MARGIN_TOP_ADJUST);
            trace_html_layout(ui, "after_top_adjust", html);

            Self::paint_html(ui, html, text_color, md_file_path, &ctx);
            trace_html_layout(ui, "after_renderer", html);

            const HTML_BLOCK_MARGIN_BOTTOM_ADJUST: f32 = -3.0;
            ui.add_space(HTML_BLOCK_MARGIN_BOTTOM_ADJUST);
            trace_html_layout(ui, "after_bottom_adjust", html);
        });
        trace_html_response(ui, html, response.response.rect);
    }
    fn paint_html(
        ui: &mut egui::Ui,
        html: &str,
        text_color: Option<egui::Color32>,
        md_file_path: &std::path::Path,
        ctx: &egui::Context,
    ) {
        let resolved_html =
            katana_core::preview::ImagePreviewOps::resolve_html_image_paths(html, md_file_path);
        let base_dir = md_file_path.parent().unwrap_or(std::path::Path::new("."));
        let parser = katana_core::html::HtmlParser::new(base_dir);
        let nodes = parser.parse(&resolved_html);
        if debug_enabled() {
            ui.ctx().data_mut(|data| {
                data.insert_temp(
                    egui::Id::new("katana.html_layout_trace.active"),
                    is_trace_target(html),
                );
            });
        }
        trace_html_layout(ui, "before_renderer", html);
        let mut renderer = crate::html_renderer::HtmlRenderer::new(ui, base_dir);
        if let Some(c) = text_color {
            renderer = renderer.text_color(c);
        }
        if let Some(action) = renderer.render(&nodes) {
            Self::follow_link(ctx, action);
        }
        if debug_enabled() {
            ui.ctx().data_mut(|data| {
                data.remove::<bool>(egui::Id::new("katana.html_layout_trace.active"));
            });
        }
    }
    fn follow_link(ctx: &egui::Context, action: katana_core::html::LinkAction) {
        match action {
            katana_core::html::LinkAction::OpenInBrowser(url) => {
                super::types::PreviewPaneUtilsOps::open_tab(ctx, &url);
            }
            katana_core::html::LinkAction::NavigateCurrentTab(path) => {
                super::types::PreviewPaneUtilsOps::open_tab(ctx, &path.to_string_lossy());
            }
        }
    }
    pub(crate) fn layout_trace_active(ctx: &egui::Context) -> bool {
        ctx.data(|data| {
            data.get_temp::<bool>(egui::Id::new("katana.html_layout_trace.active"))
                .unwrap_or(false)
        })
    }
}
fn trace_html_response(ui: &egui::Ui, html: &str, rect: egui::Rect) {
    if debug_enabled() && is_trace_target(html) {
        crate::debug_log::DebugLog::write(
            "html_layout_trace",
            format_args!(
                "stage=vertical_response frame={} html={} response=({:.1},{:.1},{:.1},{:.1}) parent_next_y={:.1} parent_min=({:.1},{:.1},{:.1},{:.1})",
                ui.ctx().cumulative_frame_nr(),
                HtmlSummary::summarize_html(html),
                rect.min.x,
                rect.min.y,
                rect.max.x,
                rect.max.y,
                ui.next_widget_position().y,
                ui.min_rect().min.x,
                ui.min_rect().min.y,
                ui.min_rect().max.x,
                ui.min_rect().max.y,
            ),
        );
    }
}

/// Records the height contributed by the HTML callback to the parent Markdown layout only when DEBUG=true.
/// Includes a short HTML sample so layout compensation can be traced within the same UI frame.
fn trace_html_layout(ui: &egui::Ui, stage: &str, html: &str) {
    if !debug_enabled() || !is_trace_target(html) {
        return;
    }
    let next = ui.next_widget_position();
    let min = ui.min_rect();
    crate::debug_log::DebugLog::write(
        "html_layout_trace",
        format_args!(
            "stage={stage} frame={} html={} body_height={:.1} cursor_height={:.1} item_spacing_y={:.1} next=({:.1},{:.1}) min=({:.1},{:.1},{:.1},{:.1}) available=({:.1},{:.1},{:.1},{:.1})",
            ui.ctx().cumulative_frame_nr(),
            HtmlSummary::summarize_html(html),
            ui.text_style_height(&egui::TextStyle::Body),
            ui.cursor().height(),
            ui.spacing().item_spacing.y,
            next.x,
            next.y,
            min.min.x,
            min.min.y,
            min.max.x,
            min.max.y,
            ui.available_rect_before_wrap().min.x,
            ui.available_rect_before_wrap().min.y,
            ui.available_rect_before_wrap().max.x,
            ui.available_rect_before_wrap().max.y,
        ),
    );
}

fn debug_enabled() -> bool {
    std::env::var("DEBUG").ok().as_deref() == Some("true")
}

fn is_trace_target(html: &str) -> bool {
    html.contains("KatanA Desktop")
        || html.contains("A fast, lightweight Markdown workspace for macOS")
        || html.contains("License-MIT-blue.svg")
        || html.contains("English |")
        || html.contains("data:image/svg+xml")
}

mod summary;
use summary::HtmlSummary;

#[cfg(test)]
#[path = "html/badge_tests.rs"]
mod tests;
