/* WHY: Refactored section entry point to maintain a clean top-level structure and manage complexity via sub-modules. */

use crate::preview_pane::RenderedSection;
use eframe::egui;
use egui_commonmark::CommonMarkCache;

mod markdown;
mod render_utils;

#[allow(unused_mut, clippy::too_many_arguments)]
pub(super) fn show_section(
    ui: &mut egui::Ui,
    cache: &mut CommonMarkCache,
    section: &RenderedSection,
    id: usize,
    md_file_path: &std::path::Path,
    _scroll_to_heading_index: Option<usize>,
    mut heading_anchors: Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
    mut block_anchors: Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
    loader: &crate::preview_pane::local_image_loader::LocalImageLoader,
    heading_offset: usize,
    global_task_list_idx: &mut usize,
    active_editor_line: Option<usize>,
    mut hovered_lines: Option<&mut Vec<std::ops::Range<usize>>>,
    global_line_offset: usize,
    search_query: Option<String>,
    search_active_index: Option<usize>,
    is_slideshow: bool,
    is_last_section: bool,
) -> Vec<(usize, char)> {
    if let RenderedSection::Markdown(md, source_lines) = section {
        return markdown::SectionMarkdownOps::render_markdown(
            ui,
            cache,
            md,
            *source_lines,
            md_file_path,
            &mut heading_anchors,
            &mut block_anchors,
            heading_offset,
            global_task_list_idx,
            active_editor_line,
            &mut hovered_lines,
            global_line_offset,
            search_query,
            search_active_index,
            is_slideshow,
            is_last_section,
        );
    }
    let mut feedback = SectionFeedback {
        block_anchors,
        hovered_lines,
        global_line_offset,
    };
    feedback.show(ui, section, id, loader);
    Vec::new()
}
struct SectionFeedback<'a> {
    block_anchors: Option<&'a mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
    hovered_lines: Option<&'a mut Vec<std::ops::Range<usize>>>,
    global_line_offset: usize,
}
impl SectionFeedback<'_> {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        section: &RenderedSection,
        id: usize,
        loader: &crate::preview_pane::local_image_loader::LocalImageLoader,
    ) {
        match section {
            RenderedSection::Image { svg_data, alt, .. } => {
                crate::preview_pane::ImageLogicOps::show_rasterized(
                    ui,
                    svg_data,
                    alt,
                    id,
                    super::image_raster::RasterizedInteraction::Hidden { state: None },
                    |_, _, _| {},
                );
            }
            RenderedSection::LocalImage { path, .. } => {
                crate::preview_pane::ImageLogicOps::show_local_image(
                    ui,
                    path,
                    id,
                    loader,
                    None,
                    None,
                    |_, _, _| {},
                );
            }
            _ => self.status(ui, section),
        }
    }
    fn status(&mut self, ui: &mut egui::Ui, section: &RenderedSection) {
        match section {
            RenderedSection::Error {
                kind,
                message,
                source_lines,
                ..
            } => {
                let text = crate::i18n::I18nOps::tf(
                    &crate::i18n::I18nOps::get().error.render_error,
                    &[("kind", kind.as_str()), ("message", message.as_str())],
                );
                self.warning(ui, text, *source_lines);
            }
            RenderedSection::CommandNotFound {
                tool_name,
                install_hint,
                source_lines,
                ..
            } => {
                let msg = crate::i18n::I18nOps::get()
                    .error
                    .missing_dependency
                    .clone()
                    .replace("{tool_name}", tool_name)
                    .replace("{install_hint}", install_hint);
                self.warning(ui, msg, *source_lines);
            }
            _ => self.placeholder(ui, section),
        }
    }
    fn warning(&mut self, ui: &mut egui::Ui, msg: impl Into<egui::RichText>, lines: usize) {
        let res = ui.label(
            msg.into()
                .color(render_utils::SectionRenderUtilsOps::warning_color(ui))
                .small(),
        );

        self.record(res.rect, res.hovered(), lines);
    }
    fn placeholder(&mut self, ui: &mut egui::Ui, section: &RenderedSection) {
        let (rect, lines) = match section {
            RenderedSection::NotInstalled {
                kind,
                message,
                source_lines,
                ..
            } => {
                let rect =
                    crate::preview_pane::image_fallback::ImageFallbackOps::show_not_installed(
                        ui, kind, message,
                    );
                (rect, *source_lines)
            }
            RenderedSection::Pending {
                kind, source_lines, ..
            } => {
                let loading = crate::widgets::LoadingPresentation::new(
                    crate::widgets::LoadingState::Pending,
                    crate::widgets::LoadingLabel::RenderingKind(kind.as_str()),
                );
                let res = crate::widgets::LoadingIndicator::show(ui, &loading);
                (res.rect, *source_lines)
            }
            _ => unreachable!("only pending or unavailable sections reach placeholder rendering"),
        };
        let hovered = ui
            .input(|i| i.pointer.hover_pos())
            .is_some_and(|pos| rect.contains(pos));
        self.record(rect, hovered, lines);
    }
    fn record(&mut self, rect: egui::Rect, is_hovered: bool, lines: usize) {
        let range = self.global_line_offset..self.global_line_offset + lines;
        if let Some(anchors) = self.block_anchors.as_mut() {
            anchors.push((range.clone(), rect));
        }
        if is_hovered && let Some(hovered) = self.hovered_lines.as_mut() {
            hovered.push(range);
        }
    }
}
