use super::activation_keyboard_tests::{page_input, selected_pdf_app};
use super::{navigation_command, navigation_response};
use crate::app::preview::keyboard_focus::PageNavigationFocusOps;
use eframe::egui;

const PAGE_COUNT: usize = 3;

fn arrow_input() -> egui::RawInput {
    page_input(vec![egui::Event::Key {
        key: egui::Key::ArrowRight,
        physical_key: Some(egui::Key::ArrowRight),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }])
}
fn modal(ui: &mut egui::Ui) {
    egui::Area::new(egui::Id::new("blocking-modal-layer"))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            crate::widgets::InteractionFacade::consume_rect(
                ui,
                "blocking-modal-input",
                ui.max_rect(),
            );
            ui.label(&crate::i18n::I18nOps::get().search.modal_title);
        });
}
fn assert_no_activation(ctx: &egui::Context, owner_path: &std::path::Path) {
    let mut activation = None;
    let mut output = ctx.run_ui(page_input(Vec::new()), |ui| {
        let response = navigation_response(ui, 0);
        activation = PageNavigationFocusOps::focus_if_activated(ui.ctx(), &response, owner_path);
    });
    output.textures_delta.clear();
    drop(output);
    assert_eq!(activation, None);
}

fn assert_disabled(ctx: &egui::Context, owner_path: &std::path::Path) {
    let mut command = None;
    let mut took_focus = false;
    let mut output = ctx.run_ui(arrow_input(), |ui| {
        ui.add_enabled_ui(false, |ui| {
            if super::prepare_navigation(ui) {
                let response = navigation_response(ui, 0);
                took_focus =
                    PageNavigationFocusOps::focus_if_activated(ui.ctx(), &response, owner_path)
                        == Some(true);
                command = navigation_command(
                    ui,
                    &response,
                    &super::keyboard_tests::frame(
                        katana_document_viewer::ViewerDocumentFormat::Pdf,
                        0,
                        PAGE_COUNT,
                    ),
                );
            }
        });
        modal(ui);
    });
    output.textures_delta.clear();
    drop(output);

    assert!(!took_focus);
    assert_eq!(command, None);
}
#[test]
fn disabled_modal_background_cannot_take_focus_or_page_on_arrow() {
    let (_directory, ctx, _app, owner_path) = selected_pdf_app();
    let page_id = egui::Id::new(("document-page-navigation", 0_u64));
    let mut output = ctx.run_ui(page_input(Vec::new()), |ui| {
        navigation_response(ui, 0).request_focus();
    });
    output.textures_delta.clear();
    drop(output);
    assert_eq!(ctx.memory(|memory| memory.focused()), Some(page_id));

    crate::app::preview::keyboard_focus::PageNavigationFocusOps::arm_for_selection(
        &ctx,
        &owner_path,
    );
    assert_disabled(&ctx, &owner_path);
    /* WHY: 無効化されたwidgetのfocusはeguiが解放するため、前景から奪い返さないことを確認する。 */
    assert_ne!(ctx.memory(|memory| memory.focused()), Some(page_id));
    assert_no_activation(&ctx, &owner_path);
}
