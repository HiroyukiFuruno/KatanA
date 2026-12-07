use crate::app_state::AppState;
use crate::shell::KatanaApp;
use std::sync::Arc;

fn app() -> KatanaApp {
    let state = AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

#[test]
fn user_entered_file_document_updates_input_and_selection() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("local.pdf");
    std::fs::write(&path, b"%PDF-1.7\n")?;
    let canonical_path = path.canonicalize()?;
    let url = url::Url::from_file_path(&canonical_path).map_err(|_| "file URL")?;
    let mut app = app();
    app.state.workspace.data = Some(katana_core::workspace::Workspace::new(
        directory.path(),
        Vec::new(),
    ));

    app.handle_open_url(&eframe::egui::Context::default(), url.to_string());

    assert_eq!(app.state.url_tab.input, url.as_str());
    assert_eq!(app.state.active_path(), Some(canonical_path));
    Ok(())
}
