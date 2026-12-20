use super::DiagramControllerOps;
use crate::preview_pane::ViewerState;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn diagram_overlay_controls_use_non_theme_overlay_tokens() {
    let idle = DiagramControllerOps::control_background_color(false, false);
    let hover = DiagramControllerOps::control_background_color(true, false);
    let active = DiagramControllerOps::control_background_color(false, true);
    let icon = DiagramControllerOps::control_icon_color(false, false);
    let border = DiagramControllerOps::control_stroke(false, false, false);
    let focus = DiagramControllerOps::control_stroke(false, false, true);
    let [idle_r, idle_g, idle_b, _] = idle.to_srgba_unmultiplied();
    let [border_r, border_g, border_b, _] = border.color.to_srgba_unmultiplied();

    assert_eq!((idle_r, idle_g, idle_b), (0, 0, 0));
    assert!(idle.a() >= 0x90);
    assert!(hover.a() > idle.a());
    assert!(active.a() > hover.a());
    assert!(icon.a() >= 0xf0);
    assert_eq!(border.width, 1.0);
    assert_eq!((border_r, border_g, border_b), (255, 255, 255));
    assert!(focus.color.a() >= 0xe0);
}

#[test]
fn fullscreen_image_and_controls_remain_disjoint_across_viewports() {
    for size in [
        egui::vec2(160.0, 240.0),
        egui::vec2(640.0, 480.0),
        egui::vec2(1920.0, 1080.0),
    ] {
        let viewport = egui::Rect::from_min_size(egui::pos2(12.0, 20.0), size);
        let (image, controls) = DiagramControllerOps::image_and_controls_rects(viewport);
        assert!(viewport.contains_rect(image));
        assert!(viewport.contains_rect(controls));
        assert_eq!(image.bottom(), controls.top());
        assert_eq!(controls.bottom(), viewport.bottom());
        assert!(image.height() >= DiagramControllerOps::minimum_image_height());
        assert_eq!(controls.height(), DiagramControllerOps::controls_height());
    }
}

#[test]
fn small_image_controls_have_their_own_region_below_the_fullscreen_button() {
    for image_height in [1.0_f32, 16.0, 44.0, 426.0] {
        let context = egui::Context::default();
        let mut rectangles = None;
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            let size = egui::vec2(
                320.0,
                image_height.max(DiagramControllerOps::minimum_image_height()),
            );
            let (image, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            let controls =
                DiagramControllerOps::draw_controls_below(ui, &mut ViewerState::default());
            rectangles = Some((image, controls));
        });
        output.textures_delta.clear();
        let (image, controls) = rectangles.expect("image and controls rendered");
        assert!(controls.top() >= image.bottom());
        assert!(!controls.intersects(image));
        assert!(image.height() >= super::BUTTON_SIZE + super::MARGIN * 2.0);
    }
}

#[test]
fn fullscreen_control_exposes_label_and_reports_click() {
    crate::i18n::I18nOps::set_language("en");
    let clicked = Arc::new(AtomicBool::new(false));
    let observed_click = Arc::clone(&clicked);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(200.0, 200.0))
        .build_ui(move |ui| {
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 200.0));
            if DiagramControllerOps::draw_fullscreen_button(ui, rect) {
                observed_click.store(true, Ordering::Relaxed);
            }
        });

    harness.get_by_label("Fullscreen").click();
    harness.step();

    assert!(clicked.load(Ordering::Relaxed));
}

#[test]
fn fullscreen_control_wins_over_image_drag_surface() {
    crate::i18n::I18nOps::set_language("en");
    let clicked = Arc::new(AtomicBool::new(false));
    let observed_click = Arc::clone(&clicked);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(200.0, 200.0))
        .build_ui(move |ui| {
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(200.0, 200.0), egui::Sense::click_and_drag());
            if DiagramControllerOps::draw_fullscreen_button(ui, rect) {
                observed_click.store(true, Ordering::Relaxed);
            }
        });

    harness.get_by_label("Fullscreen").click();
    harness.step();

    assert!(clicked.load(Ordering::Relaxed));
}
