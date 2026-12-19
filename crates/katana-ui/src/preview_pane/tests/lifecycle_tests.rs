use super::*;
#[test]
fn poll_renders_clears_is_loading_on_disconnect() {
    let mut pane = PreviewPane::default();
    let (tx, rx) = std::sync::mpsc::channel::<RenderMessage>();
    drop(tx);
    pane.render_rx = Some(rx);
    pane.is_loading = true;

    let ctx = egui::Context::default();
    pane.poll_renders(&ctx);

    assert!(
        !pane.is_loading,
        "poll_renders did not clear is_loading when disconnected"
    );
    assert!(
        pane.render_rx.is_none(),
        "poll_renders did not drop the disconnected rx"
    );
}

#[test]
fn full_render_sets_is_loading_to_true() {
    let mut pane = PreviewPane::default();
    assert!(!pane.is_loading);

    let cache = std::sync::Arc::new(katana_platform::InMemoryCacheService::default());
    with_missing_renderer_assets(|| {
        pane.full_render(
            "```mermaid\ngraph TD; A-->B;\n```",
            std::path::Path::new("test.md"),
            cache,
            false,
            1,
        );

        assert!(
            pane.is_loading,
            "full_render did not set is_loading to true"
        );
        assert!(pane.render_rx.is_some());
        pane.wait_for_renders();
    });
}

#[test]
fn abort_renders_sets_cancel_token_and_clears_state() {
    let mut pane = PreviewPane::default();
    let (_tx, rx) = std::sync::mpsc::channel::<RenderMessage>();
    pane.render_rx = Some(rx);
    pane.is_loading = true;

    assert_rendering(&pane);
    /* WHY: abort_renders sets cancel_token=true and drops render_rx.
    This is the deterministic API for cancellation — no race condition. */
    let cancel_token = pane.cancel_token.clone();
    pane.abort_renders();

    assert!(
        cancel_token.load(std::sync::atomic::Ordering::Relaxed),
        "cancel_token should be true after abort_renders"
    );
    assert!(
        pane.render_rx.is_none(),
        "render_rx should be None after abort_renders"
    );
    assert!(
        !pane.is_loading,
        "is_loading should be false after abort_renders"
    );
}

fn assert_rendering(pane: &PreviewPane) {
    assert!(
        pane.render_rx.is_some(),
        "render_rx should exist after full_render"
    );
    assert!(
        pane.is_loading,
        "is_loading should be true after full_render"
    );
}
