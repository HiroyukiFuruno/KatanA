use super::*;
#[test]
fn full_render_with_diagram_creates_pending_section_then_renders() {
    with_missing_renderer_assets(|| {
        let mut pane = PreviewPane::default();
        let source = "# Title\n```drawio\n<mxGraphModel><root></root></mxGraphModel>\n```";
        let cache = std::sync::Arc::new(katana_platform::InMemoryCacheService::default());
        pane.full_render(
            source,
            std::path::Path::new("/tmp/test.md"),
            cache,
            false,
            4,
        );

        assert!(pane.render_rx.is_some());

        pane.wait_for_renders();
        assert!(pane.render_rx.is_none());
    });
}

#[test]
fn full_render_with_force_true_resets_commonmark_cache() {
    let mut pane = PreviewPane::default();
    let source = "![image](https://example.com/test.png)";
    let cache = std::sync::Arc::new(katana_platform::InMemoryCacheService::default());

    pane.full_render(
        source,
        std::path::Path::new("/tmp/test.md"),
        cache.clone(),
        false,
        4,
    );

    pane.full_render(source, std::path::Path::new("/tmp/test.md"), cache, true, 4);
    assert!(
        pane.render_rx.is_none(),
        "Markdown-only render should not have pending background jobs"
    );
}

#[test]
fn force_refresh_preserves_same_local_image_fullscreen_transform() {
    let mut pane = PreviewPane::default();
    let cache = std::sync::Arc::new(katana_platform::InMemoryCacheService::default());
    let source = "![image](file:///tmp/fullscreen-refresh.png)";
    let document_path = std::path::Path::new("/tmp/fullscreen-refresh.png");
    pane.full_render(source, document_path, cache.clone(), false, 4);
    pane.fullscreen_image = Some(0);
    pane.fullscreen_viewer_state.zoom_in();
    pane.fullscreen_viewer_state
        .pan_by(egui::vec2(120.0, -80.0));
    pane.fullscreen_viewer_state.texture_identity = Some(ViewerTextureIdentity::local_file(
        std::path::Path::new("/tmp/fullscreen-refresh.png"),
    ));

    pane.full_render(source, document_path, cache, true, 4);

    assert_eq!(pane.fullscreen_image, Some(0));
    assert_eq!(pane.fullscreen_viewer_state.zoom, 1.25);
    assert_eq!(pane.fullscreen_viewer_state.pan, egui::vec2(120.0, -80.0));
    assert!(pane.fullscreen_viewer_state.texture.is_none());

    pane.fullscreen_viewer_state.prepare_texture(
        ViewerTextureIdentity::local_file(std::path::Path::new("/tmp/fullscreen-refresh.png")),
        crate::theme_bridge::WHITE,
    );
    assert_eq!(pane.fullscreen_viewer_state.zoom, 1.25);
    assert_eq!(pane.fullscreen_viewer_state.pan, egui::vec2(120.0, -80.0));
}

#[test]
fn force_refresh_closes_fullscreen_when_local_image_changes() {
    let mut pane = PreviewPane::default();
    let cache = std::sync::Arc::new(katana_platform::InMemoryCacheService::default());
    let document_path = std::path::Path::new("/tmp/fullscreen-refresh.png");
    pane.full_render(
        "![before](file:///tmp/before.png)",
        document_path,
        cache.clone(),
        false,
        4,
    );
    pane.fullscreen_image = Some(0);

    pane.full_render(
        "![after](file:///tmp/after.png)",
        document_path,
        cache,
        true,
        4,
    );

    assert!(pane.fullscreen_image.is_none());
    assert_eq!(pane.fullscreen_viewer_state, ViewerState::default());
}

#[test]
fn test_coverage_gap_fillers_rendering_logic() {
    with_missing_renderer_assets(|| {
        let mut pane = PreviewPane::default();
        let cache = std::sync::Arc::new(katana_platform::InMemoryCacheService::default());

        let source = "```drawio\nhttp://invalidxml\n```";
        pane.full_render(
            source,
            std::path::Path::new("/tmp/test.md"),
            cache.clone(),
            false,
            1,
        );
        pane.wait_for_renders();

        pane.concurrency_reduction_requested = false;
        pane.full_render(
            source,
            std::path::Path::new("/tmp/test.md"),
            cache.clone(),
            true,
            1,
        );
        pane.wait_for_renders();
    });
}
