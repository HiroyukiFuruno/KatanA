use crate::app::workspace::WorkspaceTabSessionV2;
use crate::shell::KatanaApp;

pub(super) fn parse_session_json(
    app: &mut KatanaApp,
    cache_json: &str,
) -> (Vec<(String, bool)>, Option<usize>) {
    match serde_json::from_str::<WorkspaceTabSessionV2>(cache_json) {
        Ok(v2) => {
            let active_path = v2.active_path.clone();
            let to_open: Vec<(String, bool)> =
                v2.tabs.into_iter().map(|t| (t.path, t.pinned)).collect();
            let active_idx = active_path
                .as_ref()
                .and_then(|path| to_open.iter().position(|(item, _)| item == path));
            app.state.workspace.expanded_directories = v2
                .expanded_directories
                .into_iter()
                .map(std::path::PathBuf::from)
                .collect();
            app.state.document.tab_groups = v2.groups;
            (to_open, active_idx)
        }
        Err(_) => parse_legacy_session(app, cache_json),
    }
}

fn parse_legacy_session(
    app: &mut KatanaApp,
    cache_json: &str,
) -> (Vec<(String, bool)>, Option<usize>) {
    #[derive(serde::Deserialize)]
    struct LegacyTabState {
        tabs: Vec<String>,
        active_idx: Option<usize>,
        #[serde(default)]
        expanded_directories: std::collections::HashSet<String>,
    }
    match serde_json::from_str::<LegacyTabState>(cache_json) {
        Ok(state) => {
            let to_open = state.tabs.into_iter().map(|tab| (tab, false)).collect();
            app.state.workspace.expanded_directories = state
                .expanded_directories
                .into_iter()
                .map(std::path::PathBuf::from)
                .collect();
            (to_open, state.active_idx)
        }
        Err(error) => {
            tracing::warn!("Failed to deserialize tab state: {}", error);
            (vec![], None)
        }
    }
}
