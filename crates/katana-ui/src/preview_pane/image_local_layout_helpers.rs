use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};

use super::{CONTROL_COUNT, CONTROL_OFFSET, CONTROL_TOLERANCE, LayoutBounds, ZERO_AREA};

pub(super) fn assert_actual_control_bounds(harness: &Harness<'_>, bounds: LayoutBounds) {
    let messages = crate::i18n::I18nOps::get();
    let controls = &messages.preview.diagram_controller;
    let fullscreen = harness.get_by_label(&controls.fullscreen).rect();
    assert!(bounds.image.contains_rect(fullscreen));
    assert!(
        (bounds.image.right() - fullscreen.right() - CONTROL_OFFSET).abs() <= CONTROL_TOLERANCE
    );
    assert!((fullscreen.top() - bounds.image.top() - CONTROL_OFFSET).abs() <= CONTROL_TOLERANCE);
    assert_control_buttons(
        harness,
        bounds,
        [
            controls.pan_up.as_str(),
            controls.zoom_in.as_str(),
            controls.pan_left.as_str(),
            controls.reset.as_str(),
            controls.pan_right.as_str(),
            controls.trackpad_help.as_str(),
            controls.pan_down.as_str(),
            controls.zoom_out.as_str(),
        ],
        fullscreen,
    );
}

fn assert_control_buttons(
    harness: &Harness<'_>,
    bounds: LayoutBounds,
    labels: [&str; CONTROL_COUNT],
    fullscreen: egui::Rect,
) {
    let mut control_bounds = egui::Rect::NOTHING;
    for label in labels {
        let button = harness.get_by_label(label).rect();
        assert!(
            button.top() >= bounds.image.bottom(),
            "control {label}: {button:?}, image {:?}",
            bounds.image
        );
        assert_eq!(bounds.image.intersect(button).area(), ZERO_AREA);
        assert!(bounds.selection.contains_rect(button));
        control_bounds = control_bounds.union(button);
    }
    assert!((control_bounds.right() - fullscreen.right()).abs() <= CONTROL_TOLERANCE);
    assert!(bounds.selection.bottom() > bounds.image.bottom());
}
