use eframe::egui;
use katana_document_viewer::{
    DocumentFitMode, DocumentSurfaceKind, DocumentViewerCommand, ViewerDocumentFormat,
    ViewerFeature,
};

use super::super::types::DocumentSurface;
use super::super::worker::DocumentWorkerCommand;
use super::super::worker_support::{MAX_DOCUMENT_RENDER_SCALE, MIN_DOCUMENT_RENDER_SCALE};
use super::{supports, supports_navigation};

const ZOOM_STEP: f32 = 0.25;
const TOOLBAR_BORDER_WIDTH: f32 = 1.0;
const CONTROL_WIDTH: f32 = 30.0;
const CONTROL_HEIGHT: f32 = 28.0;

#[derive(Clone, Copy)]
pub(super) struct DocumentControlColors {
    pub(super) toolbar: egui::Color32,
    pub(super) button: egui::Color32,
    pub(super) border: egui::Color32,
}

pub(super) fn show_navigation_controls(
    surface: &mut DocumentSurface,
    ui: &mut egui::Ui,
    frame: &katana_document_viewer::DocumentFrame,
    messages: &crate::i18n::I18nMessages,
    colors: DocumentControlColors,
) {
    let navigation = supports_navigation(&frame.capabilities);
    if frame.format == ViewerDocumentFormat::Xlsx {
        return;
    }
    show_viewer_button(
        surface,
        ui,
        crate::Icon::ChevronLeft,
        &messages.preview.document_controller.previous,
        navigation && frame.state.active_index > 0,
        DocumentViewerCommand::Previous,
        colors,
    );
    let current = frame.state.active_index.saturating_add(1).to_string();
    let total = frame.state.item_count.to_string();
    ui.label(crate::i18n::I18nOps::tf(
        &messages.diff_review.file_counter,
        &[("current", &current), ("total", &total)],
    ));
    show_viewer_button(
        surface,
        ui,
        crate::Icon::ChevronRight,
        &messages.preview.document_controller.next,
        navigation && frame.state.active_index.saturating_add(1) < frame.state.item_count,
        DocumentViewerCommand::Next,
        colors,
    );
}

pub(super) fn show_zoom_controls(
    surface: &mut DocumentSurface,
    ui: &mut egui::Ui,
    frame: &katana_document_viewer::DocumentFrame,
    messages: &crate::i18n::I18nMessages,
    colors: DocumentControlColors,
) {
    if !supports(&frame.capabilities, ViewerFeature::Zoom) {
        return;
    }
    ui.separator();
    show_viewer_button(
        surface,
        ui,
        crate::Icon::ZoomOut,
        &messages.preview.diagram_controller.zoom_out,
        frame.state.zoom > MIN_DOCUMENT_RENDER_SCALE,
        DocumentViewerCommand::SetZoom(
            (frame.state.zoom - ZOOM_STEP).max(MIN_DOCUMENT_RENDER_SCALE),
        ),
        colors,
    );
    show_fit_buttons(surface, ui, messages, colors);
    show_viewer_button(
        surface,
        ui,
        crate::Icon::ZoomIn,
        &messages.preview.diagram_controller.zoom_in,
        frame.state.zoom < MAX_DOCUMENT_RENDER_SCALE,
        DocumentViewerCommand::SetZoom(
            (frame.state.zoom + ZOOM_STEP).min(MAX_DOCUMENT_RENDER_SCALE),
        ),
        colors,
    );
}

fn show_viewer_button(
    surface: &mut DocumentSurface,
    ui: &mut egui::Ui,
    icon: crate::Icon,
    tooltip: &str,
    enabled: bool,
    command: DocumentViewerCommand,
    colors: DocumentControlColors,
) {
    if icon_button(ui, icon, tooltip, enabled, colors) {
        surface.queue(DocumentWorkerCommand::Viewer(command));
    }
}

fn show_fit_buttons(
    surface: &mut DocumentSurface,
    ui: &mut egui::Ui,
    messages: &crate::i18n::I18nMessages,
    colors: DocumentControlColors,
) {
    if icon_button(
        ui,
        crate::Icon::ResetView,
        &messages.preview.document_controller.fit_page,
        true,
        colors,
    ) {
        surface.set_fit(DocumentFitMode::Page);
    }
    if icon_button(
        ui,
        crate::Icon::ExpandAll,
        &messages.preview.document_controller.fit_width,
        true,
        colors,
    ) {
        surface.set_fit(DocumentFitMode::Width);
    }
}

pub(super) fn show_copy_control(
    surface: &mut DocumentSurface,
    ui: &mut egui::Ui,
    frame: &katana_document_viewer::DocumentFrame,
    messages: &crate::i18n::I18nMessages,
    colors: DocumentControlColors,
) {
    if !supports(&frame.capabilities, ViewerFeature::CopyText)
        || frame.surface.kind() != DocumentSurfaceKind::Grid
    {
        return;
    }
    ui.separator();
    if icon_button(
        ui,
        crate::Icon::Copy,
        &messages.preview.document_controller.copy_active_cell,
        true,
        colors,
    ) {
        surface.queue(DocumentWorkerCommand::Viewer(
            DocumentViewerCommand::CopySelection,
        ));
    }
}

pub(super) fn document_control_colors(ui: &egui::Ui) -> DocumentControlColors {
    ui.data(|data| {
        data.get_temp::<katana_platform::theme::ThemeColors>(egui::Id::new("katana_theme_colors"))
    })
    .map_or_else(
        || DocumentControlColors {
            toolbar: ui.visuals().panel_fill,
            button: ui.visuals().widgets.inactive.weak_bg_fill,
            border: ui.visuals().widgets.noninteractive.bg_stroke.color,
        },
        |theme| DocumentControlColors {
            toolbar: crate::theme_bridge::ThemeBridgeOps::rgb_to_color32(
                theme.system.panel_background,
            ),
            button: crate::theme_bridge::ThemeBridgeOps::rgb_to_color32(theme.system.background),
            border: crate::theme_bridge::ThemeBridgeOps::rgb_to_color32(theme.system.border),
        },
    )
}

fn icon_button(
    ui: &mut egui::Ui,
    icon: crate::Icon,
    tooltip: &str,
    enabled: bool,
    colors: DocumentControlColors,
) -> bool {
    let button = icon
        .button_on_fill(ui, crate::icon::IconSize::Medium, colors.button)
        .stroke(egui::Stroke::new(TOOLBAR_BORDER_WIDTH, colors.border))
        .min_size(egui::vec2(CONTROL_WIDTH, CONTROL_HEIGHT));
    ui.add_enabled(enabled, button)
        .on_hover_text(tooltip)
        .clicked()
}
