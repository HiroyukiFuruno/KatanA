mod pass;
use crate::preview_pane::{RenderedSection, SectionLifecycle, ViewerState};
use eframe::egui::{self};
use egui_commonmark::CommonMarkCache;

pub use super::types::SectionLogicOps;

impl SectionLogicOps {
    pub(crate) fn mark_drawn_and_anchor(
        rect: egui::Rect,
        i: usize,
        lines_in_section: usize,
        global_line_offset: usize,
        section_lifecycle: &mut Option<&mut Vec<SectionLifecycle>>,
        block_anchors: &mut Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
    ) {
        if let Some(lifecycle) = section_lifecycle.as_mut().filter(|l| i < l.len()) {
            lifecycle[i].is_drawn = true;
        }
        if let Some(anchors) = block_anchors.as_mut() {
            anchors.push((
                global_line_offset..global_line_offset + lines_in_section,
                rect,
            ));
        }
    }

    #[allow(unused_mut, clippy::too_many_arguments)]
    pub(crate) fn show_section(
        ui: &mut egui::Ui,
        cache: &mut CommonMarkCache,
        section: &RenderedSection,
        id: usize,
        md_file_path: &std::path::Path,
        scroll_to_heading_index: Option<usize>,
        heading_anchors: Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
        block_anchors: Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
        loader: &crate::preview_pane::local_image_loader::LocalImageLoader,
        heading_offset: usize,
        global_task_list_idx: &mut usize,
        active_editor_line: Option<usize>,
        hovered_lines: Option<&mut Vec<std::ops::Range<usize>>>,
        global_line_offset: usize,
        search_query: Option<String>,
        search_active_index: Option<usize>,
        is_slideshow: bool,
        is_last_section: bool,
    ) -> Vec<(usize, char)> {
        super::section_show::show_section(
            ui,
            cache,
            section,
            id,
            md_file_path,
            scroll_to_heading_index,
            heading_anchors,
            block_anchors,
            loader,
            heading_offset,
            global_task_list_idx,
            active_editor_line,
            hovered_lines,
            global_line_offset,
            search_query,
            search_active_index,
            is_slideshow,
            is_last_section,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_sections(
        ui: &mut egui::Ui,
        cache: &mut CommonMarkCache,
        sections: &[RenderedSection],
        md_file_path: &std::path::Path,
        scroll_to_heading_index: Option<usize>,
        heading_anchors: Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
        block_anchors: Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
        viewer_states: Option<&mut Vec<ViewerState>>,
        loader: &crate::preview_pane::local_image_loader::LocalImageLoader,
        section_lifecycle: Option<&mut Vec<SectionLifecycle>>,
        fullscreen_request: Option<&mut Option<usize>>,
        active_editor_line: Option<usize>,
        hovered_lines: Option<&mut Vec<std::ops::Range<usize>>>,
        search_query: Option<String>,
        search_active_index: Option<usize>,
        is_slideshow: bool,
    ) -> Vec<(usize, char)> {
        let local_image_loading_context =
            super::section_local_images::LocalImageLoadingContext::for_document_path(md_file_path);

        let mut pass = pass::SectionPass {
            cache,
            md_file_path,
            scroll_to_heading_index,
            heading_anchors,
            block_anchors,
            viewer_states,
            loader,
            section_lifecycle,
            fullscreen_request,
            active_editor_line,
            hovered_lines,
            search_query,
            search_active_index,
            is_slideshow,
            section_count: sections.len(),
            local_image_loading_context,
            global_task_list_idx: 0,
            global_line_offset: 0,
            current_heading_offset: 0,
            actions: Vec::new(),
        };
        pass.render(ui, sections);
        pass.actions
    }
}
