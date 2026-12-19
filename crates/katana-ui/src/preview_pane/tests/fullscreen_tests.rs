use super::*;
#[test]
fn preview_pane_viewer_states_default_empty() {
    let pane = PreviewPane::default();
    assert!(pane.viewer_states.is_empty());
    assert!(pane.fullscreen_image.is_none());
}

#[test]
fn handle_fullscreen_request_sets_index_for_valid_image() {
    let mut pane = PreviewPane::default();
    pane.sections.push(RenderedSection::Image {
        svg_data: katana_core::markdown::svg_rasterize::RasterizedSvg::new(
            1,
            1,
            1.0,
            1.0,
            vec![0; 4],
        ),
        alt: String::new(),
        source_lines: 0,
    });
    pane.handle_fullscreen_request(Some(0), None);
    assert_eq!(pane.fullscreen_image, Some(0));
}

#[test]
fn handle_fullscreen_request_sets_index_for_valid_local_image() {
    let mut pane = PreviewPane::default();
    pane.sections.push(RenderedSection::LocalImage {
        path: std::path::PathBuf::from("light-image-controls.svg"),
        alt: "Light image control verification".to_string(),
        source_lines: 1,
    });

    pane.handle_fullscreen_request(Some(0), None);

    assert_eq!(pane.fullscreen_image, Some(0));
}

#[test]
fn handle_fullscreen_request_clears_for_out_of_bounds_index() {
    let mut pane = PreviewPane::default();
    pane.handle_fullscreen_request(Some(99), None);
    assert!(pane.fullscreen_image.is_none());
}

#[test]
fn handle_fullscreen_request_clears_for_non_image_section() {
    let mut pane = PreviewPane::default();
    pane.sections
        .push(RenderedSection::Markdown("# Hello".to_string(), 1));
    pane.handle_fullscreen_request(Some(0), None);
    assert!(pane.fullscreen_image.is_none());
}

#[test]
fn handle_fullscreen_request_noop_on_none() {
    let mut pane = PreviewPane::default();
    pane.handle_fullscreen_request(None, None);
    assert!(pane.fullscreen_image.is_none());
}

#[test]
fn handle_fullscreen_request_clears_stale_index() {
    let mut pane = PreviewPane::default();
    pane.sections.push(RenderedSection::Image {
        svg_data: katana_core::markdown::svg_rasterize::RasterizedSvg::new(
            1,
            1,
            1.0,
            1.0,
            vec![0; 4],
        ),
        alt: String::new(),
        source_lines: 0,
    });
    pane.fullscreen_image = Some(0);
    pane.sections.clear();
    pane.handle_fullscreen_request(None, None);
    assert!(pane.fullscreen_image.is_none());
}

#[test]
fn fullscreen_viewer_state_is_independent() {
    let mut pane = PreviewPane::default();
    pane.viewer_states.push(ViewerState::default());
    pane.viewer_states[0].zoom_in();
    assert!((pane.fullscreen_viewer_state.zoom - 1.0).abs() < f32::EPSILON);
    assert_eq!(pane.fullscreen_viewer_state.pan, egui::Vec2::ZERO);
}

#[test]
fn fullscreen_viewer_state_resets_on_close() {
    let mut pane = PreviewPane::default();
    pane.fullscreen_viewer_state.zoom_in();
    pane.fullscreen_viewer_state.pan_right();
    assert!(pane.fullscreen_viewer_state.zoom > 1.0);
    pane.fullscreen_viewer_state.reset();
    assert!((pane.fullscreen_viewer_state.zoom - 1.0).abs() < f32::EPSILON);
    assert_eq!(pane.fullscreen_viewer_state.pan, egui::Vec2::ZERO);
}

#[test]
fn test_fullscreen_viewer_state_apply_result() {
    let mut pane = PreviewPane::default();
    let ctx = egui::Context::default();
    pane.fullscreen_image = Some(0);
    pane.fullscreen_viewer_state.zoom_in();
    assert_ne!(pane.fullscreen_viewer_state.zoom, 1.0);

    pane.apply_fullscreen_result(None, Some(&ctx));
    assert_eq!(pane.fullscreen_image, None);
    assert_eq!(pane.fullscreen_viewer_state.zoom, 1.0);

    pane.fullscreen_image = Some(0);
    pane.fullscreen_viewer_state.zoom_in();
    pane.apply_fullscreen_result(Some(0), Some(&ctx));
    assert_eq!(pane.fullscreen_image, Some(0));
    /* WHY: Does NOT reset. */
    assert_ne!(pane.fullscreen_viewer_state.zoom, 1.0);
}

#[test]
fn test_handle_fullscreen_request_context_logic() {
    let mut pane = PreviewPane::default();
    let ctx = egui::Context::default();

    pane.sections.push(RenderedSection::Image {
        svg_data: katana_core::markdown::svg_rasterize::RasterizedSvg::new(
            1,
            1,
            1.0,
            1.0,
            vec![0; 4],
        ),
        alt: "Diagram A".to_string(),
        source_lines: 0,
    });

    pane.handle_fullscreen_request(Some(0), Some(&ctx));
    assert_eq!(pane.fullscreen_image, Some(0));
    /* WHY: context default is window mode */
    assert!(!pane.was_os_fullscreen_before_modal);
}

#[test]
fn test_viewer_state_debug() {
    let state = ViewerState::default();
    let debug_str = format!("{:?}", state);
    assert!(debug_str.contains("ViewerState"));
}
