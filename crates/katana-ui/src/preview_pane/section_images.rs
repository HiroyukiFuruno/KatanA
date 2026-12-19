use crate::preview_pane::types::{SectionImageOps, SectionLogicOps};
use katana_core::markdown::svg_rasterize::RasterizedSvg;

impl SectionImageOps {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn handle_image_section(
        ui: &mut egui::Ui,
        svg_data: &RasterizedSvg,
        alt: &str,
        i: usize,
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
        let display = ImageSection::new(
            ui,
            i,
            global_line_offset,
            lines_in_section,
            active_editor_line,
            is_slideshow,
        );
        let state = display.state(viewer_states);
        let interaction = if display.controls {
            super::image_raster::RasterizedInteraction::Visible {
                state,
                fullscreen_request,
            }
        } else {
            super::image_raster::RasterizedInteraction::Hidden { state }
        };
        let rect = crate::preview_pane::ImageLogicOps::show_rasterized(
            ui,
            svg_data,
            alt,
            i,
            interaction,
            |ui, rect, hovered| display.highlight(ui, rect, hovered, false),
        );
        display.record(ui, rect, section_lifecycle, block_anchors, hovered_lines);
    }
}
pub(super) struct ImageSection {
    pub(super) controls: bool,
    hover: bool,
    active: bool,
    i: usize,
    lines: std::ops::Range<usize>,
}
impl ImageSection {
    pub(super) fn new(
        ui: &egui::Ui,
        i: usize,
        global_line_offset: usize,
        lines_in_section: usize,
        active_editor_line: Option<usize>,
        is_slideshow: bool,
    ) -> Self {
        let allow_controls = SectionImageOps::interaction_controls_enabled(ui, is_slideshow);
        let allow_hover = !is_slideshow
            || ui.ctx().data(|d| {
                d.get_temp(egui::Id::new("katana_slideshow_hover_highlight"))
                    .unwrap_or(false)
            });
        let is_active = !is_slideshow
            && active_editor_line.is_some_and(|line| {
                line >= global_line_offset && line < global_line_offset + lines_in_section
            });

        Self {
            controls: allow_controls,
            hover: allow_hover,
            active: is_active,
            i,
            lines: global_line_offset..global_line_offset + lines_in_section,
        }
    }
    pub(super) fn state<'a>(
        &self,
        viewer_states: Option<&'a mut Vec<crate::preview_pane::ViewerState>>,
    ) -> Option<&'a mut crate::preview_pane::ViewerState> {
        let i = self.i;
        /* WHY: Controls can be hidden without dropping the texture handle needed by the paint command. */
        viewer_states.map(|vs| {
            if vs.len() <= i {
                vs.resize_with(i + 1, crate::preview_pane::ViewerState::default);
            }
            &mut vs[i]
        })
    }
    pub(super) fn highlight(
        &self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        is_hovered: bool,
        _local: bool,
    ) {
        if self.hover && (is_hovered || self.active) {
            let tc = ui.ctx().data(|d| {
                d.get_temp::<katana_platform::theme::ThemeColors>(egui::Id::new(
                    "katana_theme_colors",
                ))
            });
            if let Some(tc) = tc {
                let color = crate::theme_bridge::ThemeBridgeOps::rgba_to_color32(
                    tc.preview.hover_line_background,
                );
                let mut highlight_rect = rect;
                highlight_rect.min.x = ui.max_rect().min.x;
                highlight_rect.max.x = ui.max_rect().max.x;
                ui.painter().rect_filled(highlight_rect, 0.0, color);
                #[cfg(feature = "screenshot-test-hooks")]
                crate::preview_pane::overlay_inspection::PreviewOverlayInspectionOps::increment(
                    ui.ctx(),
                    |inspection| {
                        if _local {
                            inspection.local_image_hover_background_renders += 1;
                        } else {
                            inspection.image_hover_background_renders += 1;
                        }
                    },
                );
            }
        }
    }
    pub(super) fn record(
        &self,
        ui: &egui::Ui,
        rect: egui::Rect,
        section_lifecycle: &mut Option<&mut Vec<crate::preview_pane::SectionLifecycle>>,
        block_anchors: &mut Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
        hovered_lines: Option<&mut Vec<std::ops::Range<usize>>>,
    ) {
        SectionLogicOps::mark_drawn_and_anchor(
            rect,
            self.i,
            self.lines.len(),
            self.lines.start,
            section_lifecycle,
            block_anchors,
        );
        if ui.rect_contains_pointer(rect)
            && let Some(hovered) = hovered_lines
        {
            hovered.push(self.lines.clone());
        }
    }
}
impl SectionImageOps {
    fn diagram_controls_enabled(ui: &egui::Ui) -> bool {
        ui.ctx().data(|data| {
            data.get_temp(egui::Id::new("katana_preview_diagram_controls"))
                .unwrap_or(true)
        })
    }

    pub(crate) fn interaction_controls_enabled(ui: &egui::Ui, is_slideshow: bool) -> bool {
        Self::diagram_controls_enabled(ui)
            && (!is_slideshow
                || ui.ctx().data(|d| {
                    d.get_temp(egui::Id::new("katana_slideshow_diagram_controls"))
                        .unwrap_or(false)
                }))
    }
}
