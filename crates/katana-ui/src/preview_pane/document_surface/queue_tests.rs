use super::super::render_support::PendingDocumentCommands;
use super::super::worker::DocumentWorkerCommand;
use katana_document_viewer::{
    DocumentGridCommand, DocumentSurfaceCommand, DocumentViewerCommand, DocumentViewport,
};

#[test]
fn bounded_queue_preserves_navigation_and_coalesces_continuous_state() {
    let mut pending = PendingDocumentCommands::default();
    let navigation = DocumentWorkerCommand::Viewer(DocumentViewerCommand::Next);
    let previous = DocumentWorkerCommand::Viewer(DocumentViewerCommand::Previous);
    let resize = DocumentWorkerCommand::Surface(DocumentSurfaceCommand::Resize(
        DocumentViewport::new(800, 600),
    ));
    pending.push(navigation.clone());
    pending.push(resize.clone());
    pending.push(previous.clone());
    assert_eq!(Some(navigation.clone()), pending.take_next());
    assert_eq!(Some(previous), pending.take_next());
    let latest_resize = DocumentWorkerCommand::Surface(DocumentSurfaceCommand::Resize(
        DocumentViewport::new(1_280, 720),
    ));
    pending.push(latest_resize.clone());
    assert_eq!(Some(latest_resize), pending.take_next());
    assert_scroll_coalesced(&mut pending);
    assert_zoom_and_fit_are_coalesced(&mut pending);
    pending.push(navigation);
    pending.push(resize);
    pending.clear();
    assert!(pending.is_empty());
}

fn assert_scroll_coalesced(pending: &mut PendingDocumentCommands) {
    const FIRST: (u32, u32) = (10, 20);
    const LAST: (u32, u32) = (30, 40);
    let first_scroll = DocumentWorkerCommand::Surface(DocumentSurfaceCommand::Grid(
        DocumentGridCommand::ScrollTo {
            x: FIRST.0,
            y: FIRST.1,
        },
    ));
    let latest_scroll = DocumentWorkerCommand::Surface(DocumentSurfaceCommand::Grid(
        DocumentGridCommand::ScrollTo {
            x: LAST.0,
            y: LAST.1,
        },
    ));
    pending.push(first_scroll);
    pending.push(latest_scroll.clone());
    assert_eq!(Some(latest_scroll), pending.take_next());
}
const FIRST_ZOOM: f32 = 1.25;
const LAST_ZOOM: f32 = 1.5;
fn assert_zoom_and_fit_are_coalesced(pending: &mut PendingDocumentCommands) {
    let first_zoom = DocumentWorkerCommand::Viewer(DocumentViewerCommand::SetZoom(FIRST_ZOOM));
    let latest_zoom = DocumentWorkerCommand::Viewer(DocumentViewerCommand::SetZoom(LAST_ZOOM));
    pending.push(first_zoom);
    pending.push(latest_zoom.clone());
    assert_eq!(Some(latest_zoom), pending.take_next());
    let fit_page = DocumentWorkerCommand::Viewer(DocumentViewerCommand::Fit(
        katana_document_viewer::DocumentFitMode::Page,
    ));
    let fit_width = DocumentWorkerCommand::Viewer(DocumentViewerCommand::Fit(
        katana_document_viewer::DocumentFitMode::Width,
    ));
    pending.push(fit_page);
    pending.push(fit_width.clone());
    assert_eq!(Some(fit_width), pending.take_next());
    assert!(pending.is_empty());
}

#[test]
fn bounded_queue_keeps_the_most_recent_navigation_commands() {
    let mut pending = PendingDocumentCommands::default();
    for _ in 0..20 {
        pending.push(DocumentWorkerCommand::Viewer(DocumentViewerCommand::Next));
    }
    let mut count = 0;
    while pending.take_next().is_some() {
        count += 1;
    }
    assert_eq!(count, 16);
    assert!(pending.is_empty());
}

#[test]
fn document_surface_sends_only_changed_viewports() {
    let mut current = None;
    let initial = DocumentViewport::new(800, 600);
    let resized = DocumentViewport::new(1_280, 720);
    assert!(super::super::render::replace_viewport_if_changed(
        &mut current,
        initial
    ));
    assert!(!super::super::render::replace_viewport_if_changed(
        &mut current,
        initial
    ));
    assert!(super::super::render::replace_viewport_if_changed(
        &mut current,
        resized
    ));
    assert_eq!(Some(resized), current);
}
