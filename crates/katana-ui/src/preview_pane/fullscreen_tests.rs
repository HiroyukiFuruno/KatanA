use super::*;

#[test]
fn fullscreen_close_control_has_fixed_background_and_border() {
    let (background, border, icon) = fullscreen_close_control_style(1.0);
    let [background_r, background_g, background_b, background_a] =
        background.to_srgba_unmultiplied();
    let [border_r, border_g, border_b, border_a] = border.color.to_srgba_unmultiplied();
    let [icon_r, icon_g, icon_b, icon_a] = icon.to_srgba_unmultiplied();

    assert_eq!((background_r, background_g, background_b), (0, 0, 0));
    assert!(background_a >= 0xb0);
    assert_eq!(border.width, 1.0);
    assert_eq!((border_r, border_g, border_b), (255, 255, 255));
    assert!(border_a >= 0xc0);
    assert_eq!((icon_r, icon_g, icon_b), (255, 255, 255));
    assert!(icon_a >= 0xf0);
}

#[test]
fn fullscreen_interaction_preserves_zoom_on_scroll() {
    let mut viewer_state = ViewerState::default();
    viewer_state.zoom_in();
    viewer_state.zoom_in();
    let zoom_before = viewer_state.zoom;

    FullscreenInteraction {
        hovered: true,
        dragged: false,
        zoom_delta: 0.6,
        drag_delta: egui::Vec2::ZERO,
        smooth_scroll_delta: egui::vec2(0.0, 8.0),
    }
    .apply(&mut viewer_state);

    assert_eq!(viewer_state.zoom, zoom_before);
    assert_eq!(viewer_state.pan, egui::vec2(0.0, 8.0));
}

#[test]
fn fullscreen_interaction_zooms_only_when_not_scrolling() {
    let mut viewer_state = ViewerState::default();
    let expected_zoom = (viewer_state.zoom * 1.2).clamp(MIN_ZOOM, MAX_ZOOM);

    FullscreenInteraction {
        hovered: true,
        dragged: false,
        zoom_delta: 1.2,
        drag_delta: egui::Vec2::ZERO,
        smooth_scroll_delta: egui::Vec2::ZERO,
    }
    .apply(&mut viewer_state);

    assert_eq!(viewer_state.zoom, expected_zoom);
    assert_eq!(viewer_state.pan, egui::Vec2::ZERO);
}
