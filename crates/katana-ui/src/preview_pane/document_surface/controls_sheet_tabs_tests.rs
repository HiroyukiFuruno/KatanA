use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use katana_document_viewer::{
    DocumentSession, DocumentSessionConfig, DocumentViewerCommand, DocumentViewport,
    OfficeWorkerConfig,
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use super::super::{
    source::DocumentSurfaceSource,
    types::DocumentSurface,
    worker::{DocumentWorkerCommand, DocumentWorkerEvent},
};
use katana_document_viewer::DocumentFrame;
use std::sync::mpsc::{Receiver, SyncSender};
const VIEWPORT: eframe::egui::Vec2 = eframe::egui::vec2(800.0, 240.0);
const CLICK_HEIGHT: f32 = 80.0;
const RAIL_TOP: f64 = 180.0;
fn test_surface(
    source: &DocumentSurfaceSource,
    generation: u64,
    command_tx: SyncSender<DocumentWorkerCommand>,
    event_rx: Receiver<DocumentWorkerEvent>,
) -> Arc<Mutex<DocumentSurface>> {
    Arc::new(Mutex::new(super::super::types::DocumentSurface {
        generation,
        source: source.descriptor(),
        cancellation: Default::default(),
        command_tx: Some(command_tx),
        event_rx,
        frame: None,
        border_cache: Default::default(),
        filter_ui: Default::default(),
        fonts: Default::default(),
        failure: None,
        painter: Default::default(),
        loading: false,
        command_in_flight: false,
        pending_commands: Default::default(),
        viewport: None,
        started_at: std::time::Instant::now(),
    }))
}
fn assert_initial_layout(
    rendered_surface: Arc<Mutex<DocumentSurface>>,
    command_rx: &Receiver<DocumentWorkerCommand>,
    first_label: &str,
) {
    let mut harness = Harness::builder().with_size(VIEWPORT).build_ui(move |ui| {
        rendered_surface.lock().expect("surface lock").show(ui);
    });

    harness.step();
    let resize = command_rx.try_recv().expect("initial viewport resize");
    assert!(matches!(
        resize,
        super::super::worker::DocumentWorkerCommand::Surface(
            katana_document_viewer::DocumentSurfaceCommand::Resize(_)
        )
    ));
    let sheet_tab = harness.get_by_label(first_label);
    let bounds = sheet_tab
        .accesskit_node()
        .raw_bounds()
        .expect("sheet tab bounds");
    assert!(
        bounds.y0 >= RAIL_TOP,
        "sheet tab must remain on the bottom rail"
    );
    assert!(
        bounds.y1 <= f64::from(VIEWPORT.y),
        "sheet tab must remain inside the viewport"
    );
    drop(harness);
}
fn assert_jump(source: &DocumentSurfaceSource, click_frame: DocumentFrame, first_label: &str) {
    const CLICK_GENERATION: u64 = 92;
    let (click_tx, click_rx) = std::sync::mpsc::sync_channel(1);
    let (_click_event_tx, click_event_rx) = std::sync::mpsc::channel();
    let click_surface = test_surface(source, CLICK_GENERATION, click_tx, click_event_rx);
    let rendered_click_surface = Arc::clone(&click_surface);
    let mut click_harness = Harness::builder()
        .with_size(eframe::egui::vec2(VIEWPORT.x, CLICK_HEIGHT))
        .build_ui(move |ui| {
            super::show_sheet_tabs(
                &mut rendered_click_surface.lock().expect("surface lock"),
                ui,
                &click_frame,
            );
        });
    click_harness.get_by_label(first_label).click();
    click_harness.step();

    assert_eq!(
        click_rx.try_recv().expect("sheet jump command"),
        super::super::worker::DocumentWorkerCommand::Viewer(DocumentViewerCommand::JumpTo(0))
    );
}
fn open_sheet() -> (DocumentSurfaceSource, DocumentSession) {
    const SIZE: (u32, u32) = (800, 240);
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/screenshot/fixtures/v0-22-38-multi-format/representative.xlsx");
    let mut source = super::super::source::DocumentSurfaceSource::local(&fixture)
        .expect("representative xlsx source");
    let viewer_source = source.take_viewer_source().expect("viewer source");
    let worker = super::super::painter_tests::office_worker();
    let config = DocumentSessionConfig::new(DocumentViewport::new(SIZE.0, SIZE.1))
        .office_worker(OfficeWorkerConfig::new(worker));
    let session = DocumentSession::open(viewer_source, config).expect("xlsx session");
    (source, session)
}
#[test]
fn xlsx_sheet_tab_stays_in_view_and_dispatches_jump_from_its_real_hit_target() {
    let (source, mut session) = open_sheet();
    let frame = session.frame().expect("xlsx frame");
    let click_frame = frame.clone();
    let border_cache =
        super::super::painter_grid_borders::prepare(&frame.surface).expect("xlsx border cache");
    let first_label = frame
        .surface
        .item_labels()
        .first()
        .cloned()
        .expect("first sheet label");

    let (command_tx, command_rx) = std::sync::mpsc::sync_channel(1);
    let (_event_tx, event_rx) = std::sync::mpsc::channel();

    let surface = test_surface(&source, 91, command_tx, event_rx);
    {
        let mut initial = surface.lock().expect("surface lock");
        initial.frame = Some(frame);
        initial.border_cache = border_cache;
    }
    assert_initial_layout(Arc::clone(&surface), &command_rx, &first_label);
    assert_jump(&source, click_frame, &first_label);
}
