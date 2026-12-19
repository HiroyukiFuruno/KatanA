use super::super::super::render_utils::SectionRenderUtilsOps;
use super::super::anchors::MarkdownAnchorOps;
use super::super::tasks::MarkdownTaskOps;
use super::super::theme::MarkdownThemeOps;
use crate::preview_pane::*;
use eframe::egui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use katana_core::markdown::color_preset::DiagramColorPreset;

use super::super::theme::ThemeColorsSet;
#[path = "markdown_viewer.rs"]
mod viewer;
type Anchors = Vec<(std::ops::Range<usize>, egui::Rect)>;
#[derive(Default)]
struct CapturedSpans {
    blocks: Anchors,
    hovered: Vec<std::ops::Range<usize>>,
}
struct MarkdownPass<'a> {
    md: &'a str,
    source_lines: usize,
    md_file_path: &'a std::path::Path,
    heading_offset: usize,
    active_editor_line: Option<usize>,
    global_line_offset: usize,
    search_query: Option<String>,
    search_active_index: Option<usize>,
    is_slideshow: bool,
    is_last_section: bool,
    collect_blocks: bool,
    collect_hover: bool,
}
pub(crate) struct MarkdownRendererOps;

impl MarkdownRendererOps {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_markdown(
        ui: &mut egui::Ui,
        cache: &mut CommonMarkCache,
        md: &str,
        source_lines: usize,
        md_file_path: &std::path::Path,
        heading_anchors: &mut Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
        block_anchors: &mut Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
        heading_offset: usize,
        global_task_list_idx: &mut usize,
        active_editor_line: Option<usize>,
        hovered_lines: &mut Option<&mut Vec<std::ops::Range<usize>>>,
        global_line_offset: usize,
        search_query: Option<String>,
        search_active_index: Option<usize>,
        is_slideshow: bool,
        is_last_section: bool,
    ) -> Vec<(usize, char)> {
        let pass = MarkdownPass {
            md,
            source_lines,
            md_file_path,
            heading_offset,
            active_editor_line,
            global_line_offset,
            search_query,
            search_active_index,
            is_slideshow,
            is_last_section,
            collect_blocks: block_anchors.is_some(),
            collect_hover: hovered_lines.is_some(),
        };
        PreviewPaneUtilsOps::with_preview_text_style(ui, |ui| {
            let mut spans = CapturedSpans::default();
            let previous_anchor_count = heading_anchors.as_ref().map_or(0, |a| a.len());
            let tasks = pass.show(ui, cache, heading_anchors.as_deref_mut(), &mut spans);
            pass.publish(
                ui.ctx(),
                heading_anchors,
                block_anchors,
                hovered_lines,
                previous_anchor_count,
                spans,
            );
            pass.task_actions(tasks, global_task_list_idx)
        })
    }
}
impl MarkdownPass<'_> {
    fn task_actions(
        &self,
        tasks: Vec<egui_commonmark::TaskListAction>,
        global_task_list_idx: &mut usize,
    ) -> Vec<(usize, char)> {
        let mut actions = Vec::new();
        MarkdownTaskOps::process_task_list_actions(
            self.md,
            tasks,
            global_task_list_idx,
            &mut actions,
        );
        actions
    }
    fn publish(
        &self,
        ctx: &egui::Context,
        heading_anchors: &mut Option<&mut Anchors>,
        block_anchors: &mut Option<&mut Anchors>,
        hovered_lines: &mut Option<&mut Vec<std::ops::Range<usize>>>,
        previous_anchor_count: usize,
        spans: CapturedSpans,
    ) {
        MarkdownAnchorOps::process_anchors(
            ctx,
            self.md,
            self.global_line_offset,
            heading_anchors,
            block_anchors,
            hovered_lines,
            previous_anchor_count,
            spans.blocks,
            spans.hovered,
        );
    }
    fn active_range(&self) -> Option<std::ops::Range<usize>> {
        let line = self.active_editor_line?;
        let start = self.global_line_offset;
        if line < start || line >= start + self.source_lines {
            return None;
        }
        SectionRenderUtilsOps::byte_range_for_line(self.md, line - start)
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        cache: &mut CommonMarkCache,
        headings: Option<&mut Anchors>,
        spans: &mut CapturedSpans,
    ) -> Vec<egui_commonmark::TaskListAction> {
        #[cfg(feature = "screenshot-test-hooks")]
        crate::preview_pane::overlay_inspection::PreviewOverlayInspectionOps::increment(
            ui.ctx(),
            |inspection| {
                inspection.markdown_section_renders += 1;
            },
        );
        let colors = MarkdownThemeOps::extract_theme_colors(ui);
        let path = self.md_file_path.to_path_buf();
        let binding = move |ui: &mut egui::Ui, html: &str| {
            HtmlLogicOps::render_html_block(ui, html, colors.text, &path)
        };
        let active = self.active_range();
        let highlight = crate::widgets::MarkdownHooksOps::katana_list_item_highlight(
            active.clone(),
            colors.active_bg.unwrap_or(crate::theme_bridge::TRANSPARENT),
            colors.hover_bg.unwrap_or(crate::theme_bridge::TRANSPARENT),
        );
        let viewer = self
            .viewer(ui, &colors)
            .render_html_fn(Some(&binding))
            .custom_list_item_highlight_fn(Some(&highlight));
        let viewer = self.collect(ui, viewer, headings, spans, active);
        self.render(ui, cache, viewer, &colors)
    }
}
