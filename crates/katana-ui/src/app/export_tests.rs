use super::export_poll::ExportPoll;
use super::{DocumentOps, ExportOps};
use crate::shell::{ExportTask, KatanaApp};
use std::sync::Arc;

fn make_app() -> KatanaApp {
    let state = crate::app_state::AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

#[test]
fn export_document_rejects_html_active_document() {
    let mut app = make_app();
    let dir = tempfile::tempdir().expect("create temp directory");
    let path = dir.path().join("index.html");
    std::fs::write(&path, "<h1>Title</h1>").expect("write html fixture");

    app.handle_select_document(path.clone(), true);
    app.handle_export_document(
        &egui::Context::default(),
        crate::app_state::ExportFormat::Html,
    );

    assert!(app.export_tasks.is_empty());
    let Some((message, status_type)) = app.state.layout.status_message else {
        panic!("status message should be set");
    };
    assert_eq!(status_type, crate::app_state::StatusType::Warning);
    assert!(message.contains("index.html"));
}

#[test]
fn tool_export_spec_maps_pdf_and_image_extensions() {
    let expected = [
        ("pdf", katana_core::markdown::ExportFormat::Pdf),
        ("jpg", katana_core::markdown::ExportFormat::Jpeg),
        ("jpeg", katana_core::markdown::ExportFormat::Jpeg),
        ("png", katana_core::markdown::ExportFormat::Png),
        ("unknown", katana_core::markdown::ExportFormat::Png),
    ];

    for (extension, format) in expected {
        let (exporter, actual_format) = KatanaApp::tool_export_spec(extension);
        assert_eq!(actual_format, format, "format for {extension}");
        assert!(
            exporter.supported_formats().contains(&format),
            "exporter for {extension} must support {format:?}"
        );
    }
}

#[test]
fn completed_export_sets_success_status_and_removes_task() {
    let mut app = make_app();
    let (tx, rx) = std::sync::mpsc::channel();
    let output = std::env::temp_dir().join("katana-export-status.png");
    app.export_tasks.push(ExportTask {
        filename: "status.png".to_string(),
        rx,
        open_on_complete: false,
    });
    tx.send(Ok(output.clone())).unwrap();

    ExportPoll::poll_export(&mut app, &egui::Context::default());

    assert!(app.export_tasks.is_empty());
    assert_eq!(
        app.state
            .layout
            .status_message
            .as_ref()
            .map(|(_, status)| status),
        Some(&crate::app_state::StatusType::Success)
    );
}

#[test]
fn failed_export_sets_error_status_and_removes_task() {
    let mut app = make_app();
    let (tx, rx) = std::sync::mpsc::channel();
    app.export_tasks.push(ExportTask {
        filename: "failed.png".to_string(),
        rx,
        open_on_complete: false,
    });
    tx.send(Err("export failed".to_string())).unwrap();

    ExportPoll::poll_export(&mut app, &egui::Context::default());

    assert!(app.export_tasks.is_empty());
    assert_eq!(
        app.state
            .layout
            .status_message
            .as_ref()
            .map(|(_, status)| status),
        Some(&crate::app_state::StatusType::Error)
    );
}
