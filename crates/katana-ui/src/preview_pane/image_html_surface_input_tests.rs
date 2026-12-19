use super::*;
use crate::preview_pane::image_html_surface::HtmlBrowserSurface;

#[test]
fn keyboard_input_requests_polling_for_the_resulting_browser_frame() -> Result<(), String> {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let source = katana_document_viewer::browser_session::HtmlBrowserSource::new(
        "<input autofocus>",
        "https://example.test/index.html",
    )
    .map_err(|error| error.to_string())?;
    let mut surface = HtmlBrowserSurface::start(source);
    assert!(
        surface.start_pending_session(
            katana_document_viewer::browser_session::HtmlBrowserViewport::new(320, 240, 1.0)
                .map_err(|error| error.to_string())?
        )
    );
    surface.frame_update_deadline = None;

    surface.dispatch(HtmlBrowserInput::KeyDown {
        key: "Enter".to_string(),
    });

    assert!(surface.frame_update_deadline.is_some());
    Ok(())
}

#[test]
fn pointer_release_is_forwarded_outside_the_surface_and_clears_capture() {
    let mut surface = HtmlBrowserSurface::failed("test".to_string());
    surface.primary_pointer_pressed = true;
    surface.last_pointer_position = Some(egui::pos2(20.0, 30.0));
    let viewport =
        katana_document_viewer::browser_session::HtmlBrowserViewport::new(200, 100, 2.0).unwrap();
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 50.0));

    assert_eq!(
        surface.take_pointer_release(rect, None, viewport),
        Some(HtmlBrowserInput::PointerUp {
            x: 20.0,
            y: 20.0,
            button: 0,
        })
    );
    assert!(!surface.primary_pointer_pressed);
    assert_eq!(surface.take_pointer_release(rect, None, viewport), None);
}

#[test]
fn focus_change_clears_browser_focus_without_starting_a_fallback() {
    let mut surface = HtmlBrowserSurface::failed("test".to_string());
    surface.focused = true;

    surface.apply_focus_change(Some(false));
    surface.apply_focus_change(None);

    assert!(!surface.focused);
    assert!(surface.adapter.is_none());
}

#[test]
fn downward_egui_wheel_delta_maps_to_positive_browser_scroll() {
    let viewport =
        katana_document_viewer::browser_session::HtmlBrowserViewport::new(200, 100, 2.0).unwrap();
    let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 50.0));

    assert_eq!(
        browser_scroll_delta(rect, egui::vec2(0.0, -5.0), viewport),
        egui::vec2(0.0, 10.0)
    );
}

fn scroll_input(rect: egui::Rect, pointer: egui::Pos2) -> egui::RawInput {
    const WHEEL_DELTA: f32 = -120.0;
    egui::RawInput {
        screen_rect: Some(rect),
        events: vec![
            egui::Event::PointerMoved(pointer),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, WHEEL_DELTA),
                modifiers: egui::Modifiers::NONE,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
            },
        ],
        ..Default::default()
    }
}
fn scroll_frame(
    context: &egui::Context,
    surface: &mut HtmlBrowserSurface,
    rect: egui::Rect,
    input: egui::RawInput,
) {
    let mut output = context.run_ui(input, |ui| {
        let response = ui.allocate_response(rect.size(), egui::Sense::hover());
        surface.forward_input(ui, rect, &response);
    });
    output.textures_delta.clear();
}
fn pointer_motion(rect: egui::Rect, pointer: egui::Pos2) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(rect),
        events: vec![egui::Event::PointerMoved(pointer)],
        ..Default::default()
    }
}
#[test]
fn smooth_scroll_tail_is_forwarded_without_a_second_wheel_event() -> Result<(), String> {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let source = katana_document_viewer::browser_session::HtmlBrowserSource::new(
        "<style>body { height: 4000px; }</style><p>html</p>",
        "https://example.test/index.html",
    )
    .map_err(|error| error.to_string())?;
    let viewport = katana_document_viewer::browser_session::HtmlBrowserViewport::new(320, 240, 1.0)
        .map_err(|error| error.to_string())?;
    let mut surface = HtmlBrowserSurface::start(source);
    assert!(surface.start_pending_session(viewport));
    let context = egui::Context::default();
    surface.wait_for_frame_for_test(&context, std::time::Duration::from_secs(10))?;
    let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(320.0, 240.0));
    let pointer = egui::pos2(20.0, 20.0);

    scroll_frame(&context, &mut surface, rect, scroll_input(rect, pointer));
    surface.frame_update_deadline = None;
    scroll_frame(&context, &mut surface, rect, pointer_motion(rect, pointer));
    assert!(surface.frame_update_deadline.is_some());
    assert!(surface.error.is_none());
    Ok(())
}
