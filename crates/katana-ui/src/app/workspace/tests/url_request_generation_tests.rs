use crate::app::workspace::{ExplorerLoadType, WorkspaceOps};
use crate::shell::KatanaApp;
use crate::state::{FetchedUrlSource, HtmlSource, HtmlSourceError, PendingUrlRequest};
use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry, workspace::Workspace};
use katana_platform::{InMemoryCacheService, SettingsService};
use std::{path::PathBuf, sync::Arc, time::Instant};

const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

mod selection;

fn make_app() -> KatanaApp {
    let mut state = crate::app_state::AppState::new(
        AiProviderRegistry::new(),
        PluginRegistry::new(),
        SettingsService::default(),
        Arc::new(InMemoryCacheService::default()),
    );
    state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    KatanaApp::new(state)
}

fn queue_request(
    app: &mut KatanaApp,
    target_document: Option<PathBuf>,
    source_url: &str,
) -> std::sync::mpsc::Sender<Result<FetchedUrlSource, HtmlSourceError>> {
    let (sender, response_rx) = std::sync::mpsc::channel();
    app.state
        .url_tab
        .pending_url_requests
        .push_back(PendingUrlRequest {
            response_rx,
            target_document,
            source_url: source_url.to_string(),
            order: None,
            selection_owner: None,
            deadline: Instant::now() + REQUEST_TIMEOUT,
        });
    app.state.url_tab.is_loading = true;
    sender
}

fn queued_explorer_result(
    app: &mut KatanaApp,
    load_type: ExplorerLoadType,
    result: Result<Workspace, katana_core::workspace::WorkspaceError>,
    path: PathBuf,
) {
    let (sender, receiver) = std::sync::mpsc::channel();
    sender.send((load_type, path, result)).unwrap();
    app.explorer_rx = Some(receiver);
    app.state.workspace.is_loading = true;
}

fn stale_html() -> FetchedUrlSource {
    FetchedUrlSource::Html(HtmlSource {
        raw_html: "<html><body>stale HTTP response</body></html>".to_string(),
        source_url: "https://example.test/stale.html".to_string(),
        origin: "https://example.test/stale.html".to_string(),
    })
}

include!("url_request_selection_tests.rs");
include!("url_request_generation_edge_tests.rs");
