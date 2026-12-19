use super::*;
use crate::preview_pane::section_local_images::LocalImageLoadingContext;
type Anchors = Vec<(std::ops::Range<usize>, egui::Rect)>;
pub(super) struct SectionPass<'a> {
    pub(super) cache: &'a mut CommonMarkCache,
    pub(super) md_file_path: &'a std::path::Path,
    pub(super) scroll_to_heading_index: Option<usize>,
    pub(super) heading_anchors: Option<&'a mut Anchors>,
    pub(super) block_anchors: Option<&'a mut Anchors>,
    pub(super) viewer_states: Option<&'a mut Vec<ViewerState>>,
    pub(super) loader: &'a crate::preview_pane::local_image_loader::LocalImageLoader,
    pub(super) section_lifecycle: Option<&'a mut Vec<SectionLifecycle>>,
    pub(super) fullscreen_request: Option<&'a mut Option<usize>>,
    pub(super) active_editor_line: Option<usize>,
    pub(super) hovered_lines: Option<&'a mut Vec<std::ops::Range<usize>>>,
    pub(super) search_query: Option<String>,
    pub(super) search_active_index: Option<usize>,
    pub(super) is_slideshow: bool,

    pub(super) section_count: usize,
    pub(super) local_image_loading_context: LocalImageLoadingContext,
    pub(super) global_task_list_idx: usize,
    pub(super) global_line_offset: usize,
    pub(super) current_heading_offset: usize,
    pub(super) actions: Vec<(usize, char)>,
}
impl SectionPass<'_> {
    pub(super) fn render(&mut self, ui: &mut egui::Ui, sections: &[RenderedSection]) {
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new("katana_preview_search_counter"), 0usize);
        });

        for (i, section) in sections.iter().enumerate() {
            ui.push_id(format!("section_{i}"), |ui| {
                let (offset, lines_in_section) = self.section_offsets(section);
                match section {
                    RenderedSection::Image { svg_data, alt, .. } => {
                        self.svg(ui, i, lines_in_section, svg_data, alt)
                    }
                    RenderedSection::LocalImage { path, .. } => {
                        self.local_image(ui, i, lines_in_section, path)
                    }
                    _ => self.standard(ui, i, section, offset),
                }
                self.global_line_offset += lines_in_section;
            });
        }
        if sections.is_empty() {
            ui.label(
                egui::RichText::new(crate::i18n::I18nOps::get().preview.no_preview.clone()).weak(),
            );
        }
    }
    fn section_offsets(&mut self, section: &RenderedSection) -> (usize, usize) {
        let mut offset = 0;
        let lines_in_section = match section {
            RenderedSection::Markdown(md, lines) => {
                offset = self.current_heading_offset;
                self.current_heading_offset +=
                    katana_core::markdown::outline::MarkdownOutlineOps::extract_outline(md)
                        .0
                        .len();
                *lines
            }
            RenderedSection::Image { source_lines, .. } => *source_lines,
            RenderedSection::LocalImage { source_lines, .. } => *source_lines,
            RenderedSection::Error { source_lines, .. } => *source_lines,
            RenderedSection::NotInstalled { source_lines, .. } => *source_lines,
            RenderedSection::Pending { source_lines, .. } => *source_lines,
            RenderedSection::CommandNotFound { source_lines, .. } => *source_lines,
        };

        (offset, lines_in_section)
    }
    fn svg(
        &mut self,
        ui: &mut egui::Ui,
        i: usize,
        lines_in_section: usize,
        svg_data: &katana_core::markdown::svg_rasterize::RasterizedSvg,
        alt: &str,
    ) {
        crate::preview_pane::types::SectionImageOps::handle_image_section(
            ui,
            svg_data,
            alt,
            i,
            lines_in_section,
            self.global_line_offset,
            self.active_editor_line,
            self.viewer_states.as_deref_mut(),
            self.fullscreen_request.as_deref_mut(),
            &mut self.section_lifecycle,
            &mut self.block_anchors,
            self.hovered_lines.as_deref_mut(),
            self.is_slideshow,
        );
    }

    fn local_image(
        &mut self,
        ui: &mut egui::Ui,
        i: usize,
        lines_in_section: usize,
        path: &std::path::Path,
    ) {
        crate::preview_pane::types::SectionImageOps::handle_local_image_section(
            ui,
            path,
            i,
            self.loader,
            self.local_image_loading_context,
            lines_in_section,
            self.global_line_offset,
            self.active_editor_line,
            self.viewer_states.as_deref_mut(),
            self.fullscreen_request.as_deref_mut(),
            &mut self.section_lifecycle,
            &mut self.block_anchors,
            self.hovered_lines.as_deref_mut(),
            self.is_slideshow,
        );
    }

    fn standard(&mut self, ui: &mut egui::Ui, i: usize, section: &RenderedSection, offset: usize) {
        let mut event_actions = SectionLogicOps::show_section(
            ui,
            self.cache,
            section,
            i,
            self.md_file_path,
            self.scroll_to_heading_index,
            self.heading_anchors.as_deref_mut(),
            self.block_anchors.as_deref_mut(),
            self.loader,
            offset,
            &mut self.global_task_list_idx,
            self.active_editor_line,
            self.hovered_lines.as_deref_mut(),
            self.global_line_offset,
            self.search_query.clone(),
            self.search_active_index,
            self.is_slideshow,
            i == self.section_count - 1,
        );
        if let Some(lifecycle) = self.section_lifecycle.as_mut()
            && i < lifecycle.len()
        {
            lifecycle[i].is_drawn = true; // Markdown and non-image error sections render directly
        }
        self.actions.append(&mut event_actions);
    }
}
