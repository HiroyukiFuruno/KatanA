use super::*;
#[cfg(feature = "external-fixture-acceptance")]
fn sidebar_ratio(frame: &BrowserFrame) -> f64 {
    const WIDTH: usize = 232;
    const DARK: [u8; 3] = [15, 23, 42];
    const TOLERANCE: u8 = 4;
    const CHANNELS: usize = 4;
    let sidebar_width = WIDTH.min(frame.viewport.width as usize);
    let pixel_count = sidebar_width * frame.viewport.height as usize;
    let matching_pixels = frame
        .pixels
        .chunks_exact(CHANNELS)
        .enumerate()
        .filter(|(index, rgba)| {
            let x = index % frame.viewport.width as usize;
            x < sidebar_width
                && rgba[0].abs_diff(DARK[0]) <= TOLERANCE
                && rgba[1].abs_diff(DARK[1]) <= TOLERANCE
                && rgba[2].abs_diff(DARK[2]) <= TOLERANCE
        })
        .count();
    matching_pixels as f64 / pixel_count as f64
}
#[cfg(feature = "external-fixture-acceptance")]
fn sidebar_source(path: &std::path::Path) -> (url::Url, HtmlBrowserSource) {
    let raw_html = std::fs::read_to_string(path).expect("external HTML fixture");
    let mut origin = url::Url::from_file_path(path.canonicalize().expect("canonical fixture"))
        .expect("file URL");
    origin.set_fragment(Some("s15"));
    let source = HtmlBrowserSource::new(raw_html, origin.as_str()).expect("HTML source");
    (origin, source)
}
#[cfg(feature = "external-fixture-acceptance")]
#[test]
fn external_requirements_fragment_keeps_the_sticky_sidebar_in_the_first_frame() {
    let Some(path) = std::env::var_os("KATANA_HTML_FIXTURE").map(std::path::PathBuf::from) else {
        return;
    };
    let (origin, source) = sidebar_source(&path);
    let viewport = HtmlBrowserViewport::new(1_280, 900, 1.0).expect("HTML viewport");
    let started_at = std::time::Instant::now();
    let mut surface = HtmlBrowserSurface::start(source);
    assert!(surface.start_pending_session(viewport));
    let ctx = egui::Context::default();
    surface
        .wait_for_frame_for_test(&ctx, std::time::Duration::from_secs(60))
        .expect("first HTML browser frame");
    let frame = surface.frame.as_ref().expect("browser frame");
    let sidebar_ratio = sidebar_ratio(frame);
    eprintln!(
        "KATANA_HTML_ACCEPTANCE origin={} scroll_y={} content_height={} first_frame_ms={} sticky_sidebar_ratio={sidebar_ratio:.4}",
        origin,
        frame.scroll_y,
        frame.content_height,
        started_at.elapsed().as_millis()
    );
    assert!(frame.scroll_y > 0.0, "#s15 must scroll the initial frame");
    assert!(
        sidebar_ratio >= 0.60,
        "the sticky sidebar disappeared at #s15; dark sidebar ratio was {sidebar_ratio:.4}"
    );
}

#[test]
fn raw_browser_frame_rgb_count_is_available_without_texture_sampling() {
    let viewport = HtmlBrowserViewport::new(2, 1, 1.0).unwrap();
    let mut surface = HtmlBrowserSurface::failed("test".to_string());
    surface.frame = Some(BrowserFrame::new(
        1,
        viewport,
        0.0,
        1.0,
        vec![232, 199, 255, 255, 0, 0, 0, 255],
    ));

    assert_eq!(surface.frame_matching_rgb_pixels([232, 199, 255]), Some(1));
    assert_eq!(surface.frame_matching_rgb_pixels([1, 2, 3]), Some(0));
    surface.frame = Some(BrowserFrame::new(
        2,
        viewport,
        0.0,
        1.0,
        vec![232, 199, 255, 255, 7, 8],
    ));
    assert_eq!(surface.frame_matching_rgb_pixels([232, 199, 255]), Some(1));
    surface.frame = None;
    assert_eq!(surface.frame_matching_rgb_pixels([232, 199, 255]), None);
}

#[test]
fn displayed_surface_rect_is_available_for_headless_targeting() {
    let mut surface = HtmlBrowserSurface::failed("test".to_string());
    let rect = egui::Rect::from_min_size(egui::pos2(12.0, 24.0), egui::vec2(320.0, 180.0));

    assert_eq!(surface.display_rect(), None);
    surface.last_display_rect = Some(rect);
    assert_eq!(surface.display_rect(), Some(rect));
}

#[test]
fn navigation_before_first_layout_replaces_the_pending_source_and_records_history() {
    let initial = HtmlBrowserSource::new("<p>Initial</p>", "https://example.com/initial")
        .expect("initial source");
    let next =
        HtmlBrowserSource::new("<p>Next</p>", "https://example.com/next").expect("next source");
    let mut surface = HtmlBrowserSurface::start(initial);

    surface.navigate(next);

    assert!(surface.adapter.is_none());
    assert_eq!(
        surface
            .pending_source
            .as_ref()
            .map(|source| source.origin.as_str()),
        Some("https://example.com/next")
    );
    assert_eq!(
        surface.navigation_history(),
        [
            "https://example.com/initial".to_owned(),
            "https://example.com/next".to_owned()
        ]
    );
}
