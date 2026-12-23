#[test]
fn node_region_rejects_displaced_clipped_and_invalid_bounds() {
    let viewport = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1280.0, 900.0));
    let tab = egui::Rect::from_min_max(egui::pos2(349.7, 839.0), egui::pos2(398.5, 862.0));
    let bounds = [250.0, 828.0, 1250.0, 872.0];
    assert!(super::assert_node_bounds(tab, viewport, bounds).is_ok());
    assert!(
        super::assert_node_bounds(tab.translate(egui::vec2(0.0, -100.0)), viewport, bounds)
            .is_err()
    );
    assert!(
        super::assert_node_bounds(tab.translate(egui::vec2(0.0, 20.0)), viewport, bounds).is_err()
    );
    for invalid in [
        [250.0, 828.0, 250.0, 872.0],
        [1250.0, 828.0, 250.0, 872.0],
        [0.0, 0.0, 1281.0, 900.0],
        [f32::NAN, 828.0, 1250.0, 872.0],
    ] {
        assert!(super::assert_node_bounds(tab, viewport, invalid).is_err());
    }
}
#[test]
fn accessibility_click_uses_logical_coordinates_at_high_dpi() {
    for scale in [1.0, 2.0] {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(400.0, 240.0))
            .with_pixels_per_point(scale)
            .build_ui_state(
                |ui, clicked| {
                    let response = ui.put(
                        egui::Rect::from_min_size(
                            egui::pos2(160.0, 100.0),
                            egui::vec2(120.0, 32.0),
                        ),
                        egui::Button::new("Coordinate target"),
                    );
                    if response.clicked() {
                        *clicked = true;
                    }
                },
                false,
            );
        harness.run();
        super::click_node(
            &mut harness,
            "Coordinate target",
            crate::request::ClickButton::Primary,
        );
        assert!(
            *harness.state(),
            "click missed the real button at scale {scale}"
        );
    }
}
#[test]
fn physical_png_bounds_scale_and_clip_the_html_surface() {
    let rect = egui::Rect::from_min_max(egui::pos2(-10.0, 20.0), egui::pos2(120.0, 90.0));

    assert_eq!(
        physical_png_bounds(rect, 200, 100, 2.0),
        Some(PngBounds {
            x: 0,
            y: 40,
            width: 200,
            height: 60,
        })
    );
}

#[test]
fn physical_png_bounds_reject_non_visible_or_invalid_rectangles() {
    let outside = egui::Rect::from_min_max(egui::pos2(150.0, 150.0), egui::pos2(200.0, 200.0));

    assert_eq!(physical_png_bounds(outside, 200, 100, 2.0), None);
    assert_eq!(physical_png_bounds(egui::Rect::NAN, 200, 100, 2.0), None);
    assert_eq!(
        physical_png_bounds(egui::Rect::EVERYTHING, 200, 100, 0.0),
        None
    );
}

#[test]
fn scroll_delta_maps_every_direction_to_one_axis() {
    assert_eq!(scroll_delta(ScrollDirection::Up, 8.0), egui::vec2(0.0, 8.0));
    assert_eq!(
        scroll_delta(ScrollDirection::Down, 8.0),
        egui::vec2(0.0, -8.0)
    );
    assert_eq!(
        scroll_delta(ScrollDirection::Left, 8.0),
        egui::vec2(8.0, 0.0)
    );
    assert_eq!(
        scroll_delta(ScrollDirection::Right, 8.0),
        egui::vec2(-8.0, 0.0)
    );
}

#[test]
fn click_staging_position_uses_the_opposite_display_quadrant() {
    let rect = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(110.0, 220.0));

    assert_eq!(
        click_staging_position(rect, egui::pos2(20.0, 30.0)),
        egui::pos2(109.0, 219.0)
    );
    assert_eq!(
        click_staging_position(rect, egui::pos2(100.0, 200.0)),
        egui::pos2(11.0, 21.0)
    );
}

#[test]
fn first_frame_latency_limit_rejects_slow_or_invalid_measurements() {
    assert!(assert_first_frame_latency("document", Duration::from_secs(1), None).is_ok());
    assert!(assert_first_frame_latency("document", Duration::from_secs(1), Some(2.0)).is_ok());
    assert!(assert_first_frame_latency("document", Duration::from_secs(3), Some(2.0)).is_err());
    assert!(assert_first_frame_latency("document", Duration::ZERO, Some(f64::NAN)).is_err());
    assert!(assert_first_frame_latency("document", Duration::ZERO, Some(0.0)).is_err());
}
