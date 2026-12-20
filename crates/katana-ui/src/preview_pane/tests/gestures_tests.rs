use super::*;

use super::image_raster::RasterizedInteraction;
use katana_core::markdown::svg_rasterize::RasterizedSvg;
fn render_gesture(
    ctx: &egui::Context,
    image: &RasterizedSvg,
    state: &mut ViewerState,
    mut fullscreen: Option<&mut Option<usize>>,
    events: Vec<egui::Event>,
) -> egui::Rect {
    let image_bounds = std::cell::Cell::new(egui::Rect::NOTHING);
    crate::test_ui::TestUiOps::run(
        ctx,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, IMAGE_VIEWPORT)),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ImageLogicOps::show_rasterized(
                    ui,
                    image,
                    "Mermaid diagram",
                    0,
                    match fullscreen.as_deref_mut() {
                        Some(request) => RasterizedInteraction::Visible {
                            state: Some(state),
                            fullscreen_request: Some(request),
                        },
                        None => RasterizedInteraction::Hidden { state: Some(state) },
                    },
                    |_, rect, _| image_bounds.set(rect),
                );
            });
        },
    );
    image_bounds.get()
}
fn zoom_and_drag(start: egui::Pos2, end: egui::Pos2, mut render: impl FnMut(Vec<egui::Event>)) {
    render(vec![
        egui::Event::PointerMoved(start),
        egui::Event::Zoom(1.5),
    ]);
    render(vec![egui::Event::PointerButton {
        pos: start,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }]);
    render(vec![egui::Event::PointerMoved(end)]);
}
#[test]
fn hidden_rasterized_image_does_not_zoom_or_pan_from_pointer_gestures() {
    let ctx = egui::Context::default();
    let image = rasterized_test_image(vec![0, 0, 0, 255]);
    let mut state = ViewerState::default();
    render_test_rasterized_image(&ctx, &mut state, &image);
    state.zoom = 1.25;
    state.pan = egui::vec2(10.0, 20.0);

    let pointer_start = egui::pos2(40.0, 40.0);
    let pointer_end = egui::pos2(90.0, 70.0);

    zoom_and_drag(pointer_start, pointer_end, |events| {
        render_gesture(&ctx, &image, &mut state, None, events);
    });
    assert_eq!(state.zoom, 1.25);
    assert_eq!(state.pan, egui::vec2(10.0, 20.0));
}

#[test]
fn visible_rasterized_image_applies_pointer_zoom_and_drag() {
    let ctx = egui::Context::default();
    let image = rasterized_test_image(vec![0, 0, 0, 255]);
    let mut state = ViewerState::default();
    render_test_rasterized_image(&ctx, &mut state, &image);
    state.zoom = 1.25;
    state.pan = egui::vec2(10.0, 20.0);
    let mut fullscreen_request = None;

    let mut render = |events| {
        render_gesture(
            &ctx,
            &image,
            &mut state,
            Some(&mut fullscreen_request),
            events,
        )
    };
    /* WHY: eguiの前フレームの当たり判定を、実際に操作する表示状態の領域で確定する。 */
    let image_rect = render(vec![]);
    let pointer_start = image_rect.min + egui::vec2(32.0, 32.0);
    let pointer_end = pointer_start + egui::vec2(50.0, 30.0);
    assert!(image_rect.contains(pointer_start));
    assert!(!image_rect.contains(pointer_end));

    zoom_and_drag(pointer_start, pointer_end, |events| {
        render(events);
    });
    assert_eq!(state.zoom, 1.875);
    assert_eq!(state.pan, egui::vec2(60.0, 50.0));
}
