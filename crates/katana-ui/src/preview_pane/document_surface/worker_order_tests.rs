const GENERATION: u64 = 7;
const ZOOM: f32 = 1.25;
use super::super::worker::{self, DocumentWorkerCommand, DocumentWorkerEvent};
use katana_document_viewer::{
    DocumentFitMode, DocumentSessionEvent, DocumentViewerCommand, DocumentViewerEvent,
    ViewerDocumentFormat,
};

fn run_worker_with_queued_commands() -> Vec<DocumentWorkerEvent> {
    let generation = GENERATION;
    let (command_tx, command_rx) = std::sync::mpsc::channel();
    command_tx
        .send(DocumentWorkerCommand::Viewer(DocumentViewerCommand::Fit(
            DocumentFitMode::Width,
        )))
        .expect("fit command");
    command_tx
        .send(DocumentWorkerCommand::Viewer(
            DocumentViewerCommand::SetZoom(ZOOM),
        ))
        .expect("zoom command");
    drop(command_tx);
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    worker::run(
        generation,
        super::representative_pdf_source(),
        command_rx,
        event_tx,
        eframe::egui::Context::default(),
        Default::default(),
    );
    event_rx.try_iter().collect()
}

fn assert_queued_command_events(events: Vec<DocumentWorkerEvent>) {
    let generation = GENERATION;
    assert_eq!(events.len(), 3);
    let session_events = events
        .into_iter()
        .map(|event| match event {
            DocumentWorkerEvent::Frame {
                generation: event_generation,
                frame,
                session_event,
                ..
            } => {
                assert_eq!(event_generation, generation);
                assert_eq!(frame.format, ViewerDocumentFormat::Pdf);
                session_event
            }
            DocumentWorkerEvent::Failure { failure, .. } => {
                panic!("document worker failed: {failure}")
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(
        session_events,
        vec![
            DocumentSessionEvent::None,
            DocumentSessionEvent::Viewer(DocumentViewerEvent::FitChanged(DocumentFitMode::Width)),
            DocumentSessionEvent::Viewer(DocumentViewerEvent::ZoomChanged(1.25)),
        ]
    );
}

#[test]
fn document_worker_applies_queued_commands_in_order() {
    assert_queued_command_events(run_worker_with_queued_commands());
}
