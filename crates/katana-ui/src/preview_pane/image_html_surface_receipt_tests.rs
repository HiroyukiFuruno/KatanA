use super::state::HtmlReceiptObservation;
use super::*;
const SIZE: (u32, u32) = (320, 240);
const DEADLINE: std::time::Duration = std::time::Duration::from_secs(10);
fn first_surface() -> Result<HtmlBrowserSurface, String> {
    let source = HtmlBrowserSource::new(
        "<html><body><p>accepted frame</p></body></html>",
        "https://example.test/receipt-frame-epoch.html",
    )
    .map_err(|error| error.to_string())?;
    let viewport =
        HtmlBrowserViewport::new(SIZE.0, SIZE.1, 1.0).map_err(|error| error.to_string())?;
    let mut surface = HtmlBrowserSurface::start(source);
    assert!(surface.start_pending_session(viewport));
    surface.wait_for_frame_for_test(&egui::Context::default(), DEADLINE)?;
    Ok(surface)
}
#[test]
fn receipt_frame_epoch_stays_bound_to_the_accepted_frame() -> Result<(), String> {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let mut surface = first_surface()?;
    let accepted = surface
        .receipt_observation()?
        .ok_or_else(|| "accepted frame observation missing".to_owned())?;
    let frame_epoch = accepted.katana_frame_renderer_session_epoch;
    let next_epoch = accepted
        .katana_renderer_session_epoch
        .checked_add(1)
        .ok_or_else(|| "fixture renderer epoch overflow".to_owned())?;
    surface.katana_renderer_session_epoch = Some(next_epoch);

    let observed = surface
        .receipt_observation()?
        .ok_or_else(|| "retained frame observation missing".to_owned())?;

    assert_eq!(surface.frame_renderer_session_epoch(), Some(frame_epoch));
    assert_eq!(observed.katana_frame_renderer_session_epoch, frame_epoch);
    assert_eq!(observed.katana_renderer_session_epoch, next_epoch);
    assert_ne!(observed.katana_frame_renderer_session_epoch, next_epoch);
    Ok(())
}

#[test]
fn receipt_observation_uses_actual_adapter_lifetime_and_accepted_reload_frame() -> Result<(), String>
{
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let source = HtmlBrowserSource::new(
        "<html><body><p>first</p></body></html>",
        "https://example.test/receipt.html",
    )
    .map_err(|error| error.to_string())?;
    let viewport = HtmlBrowserViewport::new(320, 240, 1.0).map_err(|error| error.to_string())?;
    let mut surface = HtmlBrowserSurface::start(source);
    assert!(surface.receipt_observation()?.is_none());
    assert!(surface.start_pending_session(viewport));
    let context = egui::Context::default();
    surface.wait_for_frame_for_test(&context, std::time::Duration::from_secs(10))?;
    let first = surface
        .receipt_observation()?
        .ok_or_else(|| "accepted first frame has no receipt observation".to_owned())?;

    assert_eq!(
        first.katana_frame_renderer_session_epoch,
        first.katana_renderer_session_epoch
    );

    reload(&mut surface, &context, &first)
}
fn reload(
    surface: &mut HtmlBrowserSurface,
    context: &egui::Context,
    first: &HtmlReceiptObservation,
) -> Result<(), String> {
    let reloaded = HtmlBrowserSource::new(
        "<html><body><p>second</p></body></html>",
        "https://example.test/receipt.html",
    )
    .map_err(|error| error.to_string())?;
    surface.navigate(reloaded);
    let deadline = std::time::Instant::now() + DEADLINE;
    loop {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        let update = surface
            .adapter
            .as_ref()
            .ok_or_else(|| "reload removed the browser adapter".to_owned())?
            .wait_for_update(remaining)
            .ok_or_else(|| "timed out waiting for reload frame".to_owned())?;
        surface.apply_update(context, update);
        let current = surface
            .receipt_observation()?
            .ok_or_else(|| "accepted reload frame has no receipt observation".to_owned())?;
        if current.katana_renderer_session_epoch > first.katana_renderer_session_epoch {
            assert_reloaded(&current, first);
            return Ok(());
        }
    }
}
fn assert_reloaded(current: &HtmlReceiptObservation, first: &HtmlReceiptObservation) {
    assert_eq!(
        current.katana_adapter_instance_id,
        first.katana_adapter_instance_id
    );
    assert_eq!(
        current.katana_renderer_session_epoch,
        first.katana_renderer_session_epoch + 1
    );
    assert_eq!(
        current.katana_frame_renderer_session_epoch,
        current.katana_renderer_session_epoch
    );
    assert_eq!(current.source_uri, first.source_uri);
    assert!(current.viewport_width.is_finite());
    assert!(current.viewport_height.is_finite());
    assert!(current.scroll_y.is_finite());
    assert!(current.content_height.is_finite());
}
#[test]
fn receipt_observation_rejects_non_finite_geometry() -> Result<(), String> {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let source = HtmlBrowserSource::new(
        "<html><body><p>fixture</p></body></html>",
        "https://example.test/non-finite.html",
    )
    .map_err(|error| error.to_string())?;
    let viewport = HtmlBrowserViewport::new(1, 1, 1.0).map_err(|error| error.to_string())?;
    let mut surface = HtmlBrowserSurface::start(source);
    assert!(surface.start_pending_session(viewport));
    surface.wait_for_frame_for_test(
        &egui::Context::default(),
        std::time::Duration::from_secs(10),
    )?;
    surface.frame = Some(BrowserFrame::new(
        1,
        viewport,
        f32::NAN,
        1.0,
        vec![0, 0, 0, 255],
    ));

    let error = surface.receipt_observation().unwrap_err();

    assert!(error.contains("non-finite geometry"));
    Ok(())
}
