use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use katana_document_viewer::{DocumentFrame, DocumentViewerCommand, ViewerCapabilities};

use super::super::worker::DocumentWorkerCommand;

const TEST_WIDTH: f32 = 640.0;
const TEST_HEIGHT: f32 = 80.0;

fn render_controls(
    frame: DocumentFrame,
) -> (
    Harness<'static>,
    std::sync::mpsc::Receiver<DocumentWorkerCommand>,
) {
    let (mut surface, command_rx, _event_tx) = super::super::worker_tests::idle_surface();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(TEST_WIDTH, TEST_HEIGHT))
        .build_ui(move |ui| super::show_controls(&mut surface, ui, &frame));
    harness.step();
    (harness, command_rx)
}

#[test]
fn next_navigation_button_click_dispatches_next() {
    let frame = super::super::worker_tests::test_frame();
    let (mut harness, command_rx) = render_controls(frame);
    harness
        .get_all_by_role(egui::accesskit::Role::Button)
        .nth(1)
        .expect("next navigation button")
        .click();
    harness.run();

    assert_eq!(
        command_rx.recv().expect("next command"),
        DocumentWorkerCommand::Viewer(DocumentViewerCommand::Next)
    );
}

#[test]
fn zoom_in_button_click_dispatches_bounded_zoom() {
    let frame = super::super::worker_tests::test_frame();
    let (mut harness, command_rx) = render_controls(frame);
    harness
        .get_all_by_role(egui::accesskit::Role::Button)
        .nth(5)
        .expect("zoom in button")
        .click();
    harness.run();

    assert_eq!(
        command_rx.recv().expect("zoom command"),
        DocumentWorkerCommand::Viewer(DocumentViewerCommand::SetZoom(1.25))
    );
}

#[test]
fn grid_copy_button_click_dispatches_copy_selection() {
    let mut frame = super::super::painter_tests::frame("representative.xlsx");
    frame.capabilities = ViewerCapabilities::interactive_grid();
    let (mut harness, command_rx) = render_controls(frame);
    harness
        .get_all_by_role(egui::accesskit::Role::Button)
        .next()
        .expect("copy button")
        .click();
    harness.run();

    assert_eq!(
        command_rx.recv().expect("copy command"),
        DocumentWorkerCommand::Viewer(DocumentViewerCommand::CopySelection)
    );
}
