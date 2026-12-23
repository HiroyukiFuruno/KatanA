use super::document_frames::wait_for_document_surface_idle;
use super::*;

impl Execution<'_> {
    pub(super) fn record_typography(
        &mut self,
        s: &crate::request::RecordTypographyStep,
    ) -> Result<()> {
        ensure!(
            !s.output_name.is_empty()
                && Path::new(&s.output_name).components().count() == 1
                && matches!(
                    Path::new(&s.output_name).components().next(),
                    Some(Component::Normal(_))
                ),
            "typography output_name must be a single file stem"
        );
        self.harness.run();
        wait_for_document_surface_idle(
            &mut self.harness,
            self.recording.as_mut(),
            DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS,
            "typography frame",
        )?;
        self.harness
            .render()
            .map_err(|error| anyhow::anyhow!("typography render failed: {error}"))?;
        let mut snapshot = katana_paint_metrics::capture(self.harness.output());
        let texts = snapshot["text_shapes"]
            .as_array()
            .context("missing painted text shapes")?;
        for required in &s.required_text {
            ensure!(
                texts.iter().any(|text| text["text"]
                    .as_str()
                    .is_some_and(|text| text.contains(required))),
                "required typography text was not painted: {required:?}"
            );
        }
        let anchors = self
            .harness
            .state()
            .preview_anchors_for_test()
            .context("typography capture requires an active preview")?;
        snapshot["source_anchors"] = serde_json::json!(anchors.iter().map(|(kind, lines, rect)| {
                    serde_json::json!({
                        "kind": kind,
                        "source_anchor_range_zero_based": [lines.start, lines.end],
                        "rect": { "x": rect.left(), "y": rect.top(), "width": rect.width(), "height": rect.height() }
                    })
                }).collect::<Vec<_>>());
        snapshot["configured_font_size"] = serde_json::json!(
            self.harness
                .state()
                .app_state_for_test()
                .config
                .settings
                .settings()
                .font
                .size
        );
        snapshot["schema_version"] = serde_json::json!(1);
        snapshot["accessibility_label_rects"] = serde_json::json!(s.required_text.iter().map(|label| {
                    let rects = self.harness.query_all_by_label(label).map(|node| {
                        // egui_kittest::Node::rect is already expressed in logical points.
                        let rect = node.rect();
                        serde_json::json!({ "x": rect.left(), "y": rect.top(), "width": rect.width(), "height": rect.height() })
                    }).collect::<Vec<_>>();
                    serde_json::json!({ "label": label, "rects": rects })
                }).collect::<Vec<_>>());
        let (viewport, scroll_y, content_top_y) = self
            .harness
            .state()
            .preview_geometry_for_test()
            .context("typography requires rendered Markdown geometry")?;
        snapshot["preview_geometry"] = serde_json::json!({
            "viewport": { "x": viewport.left(), "y": viewport.top(), "width": viewport.width(), "height": viewport.height() },
            "scroll_y": scroll_y,
            "content_top_y": content_top_y
        });
        let path = self.output_dir.join(format!("{}.json", s.output_name));
        std::fs::write(&path, serde_json::to_vec_pretty(&snapshot)?)
            .with_context(|| format!("failed to write typography snapshot {}", path.display()))?;
        println!("  typography snapshot: {}", path.display());
        ensure!(
            (viewport.width() - s.expected_content_viewport.width as f32).abs() <= 0.01
                && (viewport.height() - s.expected_content_viewport.height as f32).abs() <= 0.01,
            "typography content viewport mismatch: actual={:?}, expected={}x{}",
            viewport.size(),
            s.expected_content_viewport.width,
            s.expected_content_viewport.height
        );
        ensure!(
            (scroll_y - s.expected_scroll_y).abs() <= 0.01,
            "typography scroll mismatch: actual={scroll_y}, expected={}",
            s.expected_scroll_y
        );

        Ok(())
    }
}
