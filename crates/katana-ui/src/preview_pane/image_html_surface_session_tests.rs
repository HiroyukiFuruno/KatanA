use super::*;
use katana_document_viewer::browser_session::BrowserSessionAdapterError;
#[test]
fn failed_surface_preserves_typed_error_without_starting_a_fallback_session() {
    let mut surface = HtmlBrowserSurface::failed("invalid document origin".to_string());

    surface.poll(&egui::Context::default());

    assert!(surface.adapter.is_none());
    assert_eq!(surface.error.as_deref(), Some("invalid document origin"));
    assert!(surface.frame.is_none());
    assert!(surface.frame_update_deadline.is_none());
}

#[test]
fn runtime_error_discards_the_stale_browser_frame() {
    let viewport = HtmlBrowserViewport::new(1, 1, 1.0).unwrap();
    let mut surface = HtmlBrowserSurface::failed("initial".to_string());
    surface.frame = Some(BrowserFrame::new(1, viewport, 0.0, 1.0, vec![0, 0, 0, 255]));
    surface.last_pointer_position = Some(egui::pos2(1.0, 1.0));
    surface.primary_pointer_pressed = true;
    surface.focused = true;
    surface.pointer_over = true;

    surface.record_error("runtime failed".to_string());

    assert!(surface.frame.is_none());
    assert!(surface.texture.is_none());
    assert!(surface.last_pointer_position.is_none());
    assert!(!surface.primary_pointer_pressed);
    assert!(!surface.focused);
    assert!(!surface.pointer_over);
    assert_eq!(surface.error.as_deref(), Some("runtime failed"));
}

#[test]
fn worker_stop_does_not_overwrite_the_primary_browser_error() {
    let mut surface = HtmlBrowserSurface::failed("primary KRR failure".to_string());

    surface.record_adapter_error(
        "resize",
        Some("file:///workspace/index.html".to_string()),
        BrowserSessionAdapterError::WorkerStopped,
    );

    assert_eq!(surface.error.as_deref(), Some("primary KRR failure"));
}

#[test]
fn adapter_errors_include_layer_operation_document_and_cause() {
    let mut surface = HtmlBrowserSurface::failed("initial".to_string());
    surface.error = None;

    surface.record_adapter_error(
        "resize",
        Some("file:///workspace/index.html".to_string()),
        BrowserSessionAdapterError::CommandQueueFull,
    );

    let error = surface.error.as_deref().unwrap_or_default();
    assert!(error.contains("Layer: KDV worker"));
    assert!(error.contains("Operation: resize"));
    assert!(error.contains("Document: file:///workspace/index.html"));
    assert!(error.contains("Cause: browser command queue is full"));
}

#[test]
fn lifecycle_script_error_does_not_replace_the_rendered_surface() {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let source = HtmlBrowserSource::new(
            "<script>document.addEventListener('DOMContentLoaded', () => { throw new Error('lifecycle failed'); });</script>",
            "https://example.test/index.html",
        )
        .expect("valid browser source");
    let mut surface = HtmlBrowserSurface::start(source);
    assert!(
        surface.start_pending_session(HtmlBrowserViewport::new(320, 240, 1.0).expect("viewport"))
    );
    let context = egui::Context::default();
    let update = surface
        .adapter
        .as_ref()
        .expect("browser adapter")
        .wait_for_update(std::time::Duration::from_secs(10))
        .expect("worker update");
    surface.apply_update(&context, update);

    assert!(surface.error.is_none());
    let frame = surface.frame.as_ref().expect("rendered browser frame");
    assert_eq!(frame.viewport.width, 320);
    assert_eq!(frame.viewport.height, 240);
    assert!(!frame.pixels.is_empty());
    assert!(surface.texture.is_some());
}

#[test]
fn browser_session_start_waits_for_the_real_ui_viewport() {
    let source = HtmlBrowserSource::new("<p>Initial</p>", "https://example.com/initial").unwrap();
    let requested = HtmlBrowserViewport::new(320, 240, 1.0).unwrap();
    let mut surface = HtmlBrowserSurface::start(source);

    assert!(surface.adapter.is_none());
    assert!(surface.viewport.is_none());
    assert!(surface.frame_update_deadline.is_none());
    let request = surface
        .take_start_request(requested)
        .expect("pending source must create one request");

    assert_eq!(request.viewport, requested);
    assert_eq!(
        request.source.origin.as_str(),
        "https://example.com/initial"
    );
    assert!(surface.take_start_request(requested).is_none());
    assert!(surface.accepts_frame_viewport(requested));
}
