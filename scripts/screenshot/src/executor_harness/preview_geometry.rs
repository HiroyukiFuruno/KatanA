use super::document_frames::wait_for_document_surface_idle;
use super::viewport::physical_png_bounds;
use super::*;

impl Execution<'_> {
    pub(super) fn record_preview_geometry(
        &mut self,
        s: &crate::request::RecordPreviewGeometryStep,
    ) -> Result<()> {
        ensure!(
            !s.output_name.is_empty()
                && Path::new(&s.output_name).components().count() == 1
                && matches!(
                    Path::new(&s.output_name).components().next(),
                    Some(Component::Normal(_))
                ),
            "preview geometry output_name must be a single file stem"
        );
        self.harness.run();
        wait_for_document_surface_idle(
            &mut self.harness,
            self.recording.as_mut(),
            DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS,
            "preview geometry frame",
        )?;
        katana_ui::preview_pane::screenshot_test_hooks::PreviewOverlayInspectionOps::reset(
            &self.harness.ctx,
        );
        // `render()` only rasterizes the latest output, so run exactly one explicit UI pass
        // and capture its overlay counter and state as the same frame.
        self.harness.step();
        let ui_pass_frame_nr = self.harness.ctx.cumulative_frame_nr();
        katana_ui::preview_pane::screenshot_test_hooks::PreviewOverlayInspectionOps::complete(
            &self.harness.ctx,
            ui_pass_frame_nr,
        );
        let image = self
            .harness
            .render()
            .map_err(|error| anyhow::anyhow!("preview geometry render failed: {error}"))?;
        if let Some(output_name) = &s.full_screenshot_output_name {
            ensure!(
                !output_name.is_empty()
                    && Path::new(output_name).components().count() == 1
                    && matches!(
                        Path::new(output_name).components().next(),
                        Some(Component::Normal(_))
                    ),
                "preview geometry full_screenshot_output_name must be a single file stem"
            );
            let path = self.output_dir.join(format!("{output_name}.png"));
            image.save(&path).with_context(|| {
                format!(
                    "failed to write preview geometry screenshot {}",
                    path.display()
                )
            })?;
            println!("  preview geometry screenshot: {}", path.display());
        }
        let (viewport, scroll_y, content_top_y) = self
            .harness
            .state()
            .preview_geometry_for_test()
            .context("preview geometry requires rendered Markdown geometry")?;
        let physical = physical_png_bounds(
            viewport,
            image.width(),
            image.height(),
            HARNESS_PIXELS_PER_POINT,
        )
        .context("preview geometry is outside the screenshot")?;
        let expected_physical_width =
            (s.expected_content_viewport.width as f32 * HARNESS_PIXELS_PER_POINT) as u32;
        let expected_physical_height =
            (s.expected_content_viewport.height as f32 * HARNESS_PIXELS_PER_POINT) as u32;
        ensure!(
            physical.width == expected_physical_width
                && physical.height == expected_physical_height,
            "preview geometry physical crop is clipped or scaled: actual={}x{}, expected={}x{}",
            physical.width,
            physical.height,
            expected_physical_width,
            expected_physical_height
        );
        let pointer_position = self.harness.ctx.input(|input| input.pointer.hover_pos());
        let app_state = self.harness.state().app_state_for_test();
        let active_editor_line = app_state.scroll.active_editor_line;
        let hovered_preview_line_count = app_state.scroll.hovered_preview_lines.len();
        let overlays =
            katana_ui::preview_pane::screenshot_test_hooks::PreviewOverlayInspectionOps::snapshot(
                &self.harness.ctx,
            )
            .context("preview overlay inspection was not enabled for the captured UI pass")?;
        let pointer_inside_content =
            pointer_position.is_some_and(|position| viewport.contains(position));
        let interaction_state = serde_json::json!({
            "pointer_position": pointer_position.map(|position| serde_json::json!({ "x": position.x, "y": position.y })),
            "pointer_inside_content": pointer_inside_content,
            "active_editor_line": active_editor_line,
            "hovered_preview_line_count": hovered_preview_line_count,
            "diagram_control_renders": overlays.diagram_control_renders,
            "image_control_renders": overlays.image_control_renders,
            "code_copy_control_renders": overlays.code_copy_control_renders,
            "active_markdown_ranges": overlays.active_markdown_ranges,
            "hovered_markdown_spans": overlays.hovered_markdown_spans,
            "image_hover_background_renders": overlays.image_hover_background_renders,
            "local_image_hover_background_renders": overlays.local_image_hover_background_renders,
            "code_selection_renders": overlays.code_selection_renders
            ,"markdown_section_renders": overlays.markdown_section_renders
            ,"completed_ui_frame_nr": overlays.completed_ui_frame_nr
        });
        if s.require_clean_interaction_state {
            ensure!(
                !pointer_inside_content
                    && active_editor_line.is_none()
                    && hovered_preview_line_count == 0
                    && overlays.diagram_control_renders == 0
                    && overlays.image_control_renders == 0
                    && overlays.code_copy_control_renders == 0
                    && overlays.active_markdown_ranges == 0
                    && overlays.hovered_markdown_spans == 0
                    && overlays.image_hover_background_renders == 0
                    && overlays.local_image_hover_background_renders == 0
                    && overlays.code_selection_renders == 0
                    && overlays.markdown_section_renders > 0
                    && overlays.completed_ui_frame_nr == Some(ui_pass_frame_nr),
                "preview geometry capture contains interaction overlay state: {interaction_state}"
            );
        }
        let snapshot = serde_json::json!({
            "schema_version": 1,
            "pixels_per_point": HARNESS_PIXELS_PER_POINT,
            "configured_font_size": self.harness.state().app_state_for_test().config.settings.settings().font.size,
            "require_clean_interaction_state": s.require_clean_interaction_state,
            "ui_pass_frame_nr": ui_pass_frame_nr,
            "interaction_state": interaction_state,
            "preview_geometry": {
                "viewport": { "x": viewport.left(), "y": viewport.top(), "width": viewport.width(), "height": viewport.height() },
                "scroll_y": scroll_y,
                "content_top_y": content_top_y,
                "physical_crop": { "x": physical.x, "y": physical.y, "width": physical.width, "height": physical.height },
                "full_screenshot": {
                    "output_name": s.full_screenshot_output_name,
                    "width": image.width(),
                    "height": image.height()
                }
            }
        });
        let path = self.output_dir.join(format!("{}.json", s.output_name));
        std::fs::write(&path, serde_json::to_vec_pretty(&snapshot)?).with_context(|| {
            format!(
                "failed to write preview geometry snapshot {}",
                path.display()
            )
        })?;
        println!("  preview geometry snapshot: {}", path.display());
        ensure!(
            (viewport.width() - s.expected_content_viewport.width as f32).abs() <= 0.01
                && (viewport.height() - s.expected_content_viewport.height as f32).abs() <= 0.01,
            "preview geometry content viewport mismatch: actual={:?}, expected={}x{}",
            viewport.size(),
            s.expected_content_viewport.width,
            s.expected_content_viewport.height
        );
        ensure!(
            (scroll_y - s.expected_scroll_y).abs() <= 0.01,
            "preview geometry scroll mismatch: actual={scroll_y}, expected={}",
            s.expected_scroll_y
        );

        Ok(())
    }
}
