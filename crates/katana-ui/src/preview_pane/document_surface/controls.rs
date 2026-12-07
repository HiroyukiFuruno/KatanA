use eframe::egui;
use katana_document_viewer::{ViewerCapabilities, ViewerFeature};

use self::controls_groups::{
    document_control_colors, show_copy_control, show_navigation_controls, show_zoom_controls,
};
use super::types::DocumentSurface;

#[path = "controls_groups.rs"]
mod controls_groups;

const TOOLBAR_BORDER_WIDTH: f32 = 1.0;
const TOOLBAR_HORIZONTAL_MARGIN: i8 = 8;
const TOOLBAR_VERTICAL_MARGIN: i8 = 5;

pub(super) fn show_controls(
    surface: &mut DocumentSurface,
    ui: &mut egui::Ui,
    frame: &katana_document_viewer::DocumentFrame,
) {
    let messages = crate::i18n::I18nOps::get();
    let colors = document_control_colors(ui);
    let mut toolbar = egui::Frame::group(ui.style()).fill(colors.toolbar);
    toolbar.stroke = egui::Stroke::new(TOOLBAR_BORDER_WIDTH, colors.border);
    toolbar.inner_margin =
        egui::Margin::symmetric(TOOLBAR_HORIZONTAL_MARGIN, TOOLBAR_VERTICAL_MARGIN);
    toolbar.show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            show_navigation_controls(surface, ui, frame, messages, colors);
            show_zoom_controls(surface, ui, frame, messages, colors);
            show_copy_control(surface, ui, frame, messages, colors);
        });
    });
}

pub(super) fn supports_navigation(capabilities: &ViewerCapabilities) -> bool {
    [
        ViewerFeature::PageNavigation,
        ViewerFeature::GridNavigation,
        ViewerFeature::SheetNavigation,
        ViewerFeature::SlideNavigation,
    ]
    .into_iter()
    .any(|feature| supports(capabilities, feature))
}

pub(super) fn supports(capabilities: &ViewerCapabilities, feature: ViewerFeature) -> bool {
    capabilities.status(feature) == katana_document_viewer::ViewerFeatureStatus::Supported
}

#[cfg(test)]
#[path = "controls_click_tests.rs"]
mod click_tests;

#[cfg(test)]
mod tests {
    use super::{supports, supports_navigation};
    use katana_document_viewer::{ViewerCapabilities, ViewerFeature};

    #[test]
    fn capability_check_does_not_depend_on_surface_frame_storage() {
        let capabilities = ViewerCapabilities::static_page();

        assert!(supports(&capabilities, ViewerFeature::PageNavigation));
        assert!(supports(&capabilities, ViewerFeature::Zoom));
        assert!(!supports(&capabilities, ViewerFeature::GridNavigation));
        assert!(supports_navigation(&capabilities));
    }
}
