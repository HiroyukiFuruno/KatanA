use crate::preview_pane::types::SectionImageOps;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LocalImageLoadingContext {
    InlineMarkdown,
    StandaloneDocument,
}

impl LocalImageLoadingContext {
    pub(crate) fn for_document_path(path: &std::path::Path) -> Self {
        /* WHY: 画像を埋め込んだ Markdown と、画像ファイル自体のプレビューを区別する。 */
        if katana_core::workspace::TreeEntry::path_is_image(path) {
            Self::StandaloneDocument
        } else {
            Self::InlineMarkdown
        }
    }

    pub(super) fn show_indicator(
        self,
        ui: &mut egui::Ui,
        presentation: &crate::widgets::LoadingPresentation,
    ) {
        let clipped_bounds = ui.clip_rect().intersect(ui.max_rect());
        if self == Self::StandaloneDocument && clipped_bounds.is_positive() {
            crate::widgets::LoadingIndicator::show_in_rect(ui, presentation, clipped_bounds);
        } else {
            crate::widgets::LoadingIndicator::show(ui, presentation);
        }
    }
}

impl SectionImageOps {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn handle_local_image_section(
        ui: &mut egui::Ui,
        path: &std::path::Path,
        i: usize,
        loader: &crate::preview_pane::local_image_loader::LocalImageLoader,
        loading_context: LocalImageLoadingContext,
        lines_in_section: usize,
        global_line_offset: usize,
        active_editor_line: Option<usize>,
        viewer_states: Option<&mut Vec<crate::preview_pane::ViewerState>>,
        fullscreen_request: Option<&mut Option<usize>>,
        section_lifecycle: &mut Option<&mut Vec<crate::preview_pane::SectionLifecycle>>,
        block_anchors: &mut Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
        hovered_lines: Option<&mut Vec<std::ops::Range<usize>>>,
        is_slideshow: bool,
    ) {
        let display = super::section_images::ImageSection::new(
            ui,
            i,
            global_line_offset,
            lines_in_section,
            active_editor_line,
            is_slideshow,
        );
        let mut inner_req = None;
        let options = super::images::LocalImageDisplayOptions {
            loading_context,
            viewer_state: display.state(viewer_states.filter(|_| display.controls)),
            fullscreen_request: display.controls.then_some(&mut inner_req),
        };
        let rect = crate::preview_pane::ImageLogicOps::show_local_image_with_context(
            ui,
            path,
            i,
            loader,
            options,
            |ui, rect, hovered| display.highlight(ui, rect, hovered, true),
        );
        if let Some(rect) = rect {
            if let (Some(req), Some(outer)) = (inner_req, fullscreen_request) {
                *outer = Some(req);
            }
            display.record(ui, rect, section_lifecycle, block_anchors, hovered_lines);
        }
    }
}
