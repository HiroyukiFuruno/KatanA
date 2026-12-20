use super::*;
impl MarkdownPass<'_> {
    pub(super) fn viewer<'a>(
        &self,
        ui: &egui::Ui,
        theme_colors: &ThemeColorsSet,
    ) -> CommonMarkViewer<'a> {
        let preset = if ui.visuals().dark_mode {
            DiagramColorPreset::dark()
        } else {
            DiagramColorPreset::light()
        };
        let controls = crate::preview_pane::types::SectionImageOps::interaction_controls_enabled(
            ui,
            self.is_slideshow,
        );
        CommonMarkViewer::new()
            .syntax_theme_dark(preset.syntax_theme_dark)
            .syntax_theme_light(preset.syntax_theme_light)
            .search_query(self.search_query.clone())
            .heading_offset(self.heading_offset)
            .render_math_fn(Some(&MathLogicOps::render_math))
            .render_footnotes(self.is_last_section)
            .hover_bg_color(theme_colors.hover_bg)
            .show_code_copy_button(controls)
            .custom_task_box_fn(Some(&crate::widgets::MarkdownHooksOps::katana_task_box))
            .custom_task_context_menu_fn(Some(
                &crate::widgets::MarkdownHooksOps::katana_task_context_menu,
            ))
            .custom_emoji_fn(Some(
                &katana_core::emoji::EmojiRasterOps::render_apple_color_emoji_png,
            ))
            .render_table_fn(Some(
                &crate::preview_pane::extension_table::KatanaTableRenderer::render,
            ))
            .custom_text_fn(Some(&crate::os_command::ShortcutFacade::render_inline))
    }
    pub(super) fn collect<'a>(
        &self,
        ui: &egui::Ui,
        mut viewer: CommonMarkViewer<'a>,
        headings: Option<&'a mut Anchors>,
        spans: &'a mut CapturedSpans,
        active: Option<std::ops::Range<usize>>,
    ) -> CommonMarkViewer<'a> {
        if let Some(anchors) = headings {
            viewer = viewer.heading_anchors(anchors);
        }
        if self.collect_blocks {
            viewer = viewer.block_anchors(&mut spans.blocks);
        }
        if let Some(range) = active {
            viewer = viewer.active_char_range(range);
            #[cfg(feature = "screenshot-test-hooks")]
            crate::preview_pane::overlay_inspection::PreviewOverlayInspectionOps::increment(
                ui.ctx(),
                |inspection| {
                    inspection.active_markdown_ranges += 1;
                },
            );
        }
        let slideshow_hover = ui.ctx().data(|d| {
            d.get_temp(egui::Id::new("katana_slideshow_hover_highlight"))
                .unwrap_or(false)
        });
        if self.collect_hover || (self.is_slideshow && slideshow_hover) {
            viewer = viewer.hovered_spans(&mut spans.hovered);
        }

        if let Some(idx) = self.search_active_index {
            viewer = viewer.search_active_match_index(idx);
        }

        viewer
    }
    pub(super) fn render(
        &self,
        ui: &mut egui::Ui,
        cache: &mut CommonMarkCache,
        viewer: CommonMarkViewer<'_>,
        colors: &ThemeColorsSet,
    ) -> Vec<egui_commonmark::TaskListAction> {
        let search_scroll_pending = ui.ctx().data(|d| {
            d.get_temp(egui::Id::new("katana_preview_search_scroll_pending"))
                .unwrap_or(false)
        });
        let mut global_search_counter = ui.ctx().data(|d| {
            d.get_temp::<usize>(egui::Id::new("katana_preview_search_counter"))
                .unwrap_or(0)
        });
        let viewer = viewer
            .search_scroll_pending(search_scroll_pending)
            .search_match_offset(&mut global_search_counter)
            .search_query(self.search_query.clone());
        let safe_width = ui.available_width();
        let (_, newly_captured) = ui
            .scope(|ui| {
                ui.set_max_width(safe_width);

                Self::apply_theme(ui, colors);
                viewer.show_with_events(ui, cache, self.md)
            })
            .inner;
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                egui::Id::new("katana_preview_search_counter"),
                global_search_counter,
            )
        });
        newly_captured
    }
    fn apply_theme(ui: &mut egui::Ui, theme_colors: &ThemeColorsSet) {
        if let Some(color) = theme_colors.text {
            ui.visuals_mut().override_text_color = Some(color);
        }
        if let Some(border) = theme_colors.border {
            ui.visuals_mut().widgets.noninteractive.bg_stroke.color = border;
        }
        const TABLE_STRIPE_ALPHA: f32 = 0.1;
        if let Some(sel) = theme_colors.selection {
            ui.visuals_mut().selection.bg_fill = sel;
            ui.visuals_mut().faint_bg_color = sel.gamma_multiply(TABLE_STRIPE_ALPHA);
        }
    }
}
