use super::URL_SOURCE_TIMEOUT;
use super::document::{failed_document_identity, remote_document_path};
use crate::app::action::ActionOps;
use crate::app::document_contract::DocumentOps;
use crate::app::url_source::ValidatedHttpUrl;
use crate::app_state::AppAction;
use crate::shell::KatanaApp;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const HTML: &str =
    "<html><body><details><summary>More</summary><p>Body</p></details></body></html>";
const RESPONSE_COUNT: usize = 2;
const URL_LOAD_TIMEOUT: Duration = Duration::from_secs(2);
const BROWSER_UPDATE_TIMEOUT: Duration = Duration::from_secs(10);

mod closing;
mod failures;
mod file_url;
mod http;
mod reload;
mod resources;
mod server;
mod wait;
use server::*;
use wait::*;
type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
type RequestLog = std::sync::Arc<std::sync::Mutex<Vec<String>>>;
type LoggedTestServer = (String, RequestLog, thread::JoinHandle<std::io::Result<()>>);

fn pending_url_request(
    source_url: &str,
    target_document: Option<std::path::PathBuf>,
    deadline: Instant,
) -> (
    std::sync::mpsc::Sender<Result<crate::state::FetchedUrlSource, crate::state::HtmlSourceError>>,
    crate::state::PendingUrlRequest,
) {
    let (sender, response_rx) = std::sync::mpsc::channel();
    (
        sender,
        crate::state::PendingUrlRequest {
            response_rx,
            target_document,
            source_url: source_url.to_string(),
            order: None,
            selection_owner: None,
            deadline,
        },
    )
}

fn app() -> KatanaApp {
    let state = crate::app_state::AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}
