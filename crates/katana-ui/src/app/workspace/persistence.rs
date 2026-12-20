use super::manage::compute_workspace_hash;
use super::*;
use std::path::Path;

#[cfg(test)]
mod tests;

pub(super) fn save_workspace_state(app: &mut KatanaApp) {
    update_workspace_settings(app);
    let root = match app.state.workspace.data.as_ref() {
        Some(ws) if !app.state.workspace.is_temporary_root(&ws.root) => ws.root.clone(),
        Some(_) => {
            queue_settings_only(app, "Failed to queue temporary workspace settings");
            return;
        }
        None => {
            queue_settings_only(app, "Failed to queue workspace tab state");
            return;
        }
    };
    queue_global_workspace_state(app, &root);
    let (state_key, state) = build_workspace_tab_session(app, &root);
    queue_workspace_tab_state(app, &state_key, state);
}

fn update_workspace_settings(app: &mut KatanaApp) {
    let idx = app.state.document.active_doc_idx;
    let open_tabs: Vec<String> = app
        .state
        .document
        .open_documents
        .iter()
        .map(|d| d.path.display().to_string())
        .filter(|p| !p.starts_with("Katana://"))
        .collect();
    {
        let settings = app.state.config.settings.settings_mut();
        settings.workspace.open_tabs = open_tabs;
        settings.workspace.active_tab_idx = idx;
    }
}

fn queue_settings_only(app: &mut KatanaApp, reason: &str) {
    if let Err(e) = app
        .state
        .config
        .settings
        .enqueue_save_workspace_state(None, None)
    {
        tracing::warn!("{reason}: {e}");
        app.state.config.workspace_save_error = Some(e.to_string());
    }
}

fn queue_global_workspace_state(app: &mut KatanaApp, root: &Path) {
    let root = root.display().to_string();
    let global_state = app.state.global_workspace.state_mut();
    if global_state
        .open_workspace_tabs
        .iter()
        .any(|path| path == &root)
    {
        global_state.active_workspace = Some(root);
        if let Err(e) = app.state.global_workspace.enqueue_save() {
            tracing::warn!("Failed to queue workspace tab state: {}", e);
            app.state.config.workspace_save_error = Some(e.to_string());
        }
    }
}

fn build_workspace_tab_session(app: &KatanaApp, root: &Path) -> (String, WorkspaceTabSessionV2) {
    let state_key = compute_workspace_hash(&root.to_string_lossy());
    let state = WorkspaceTabSessionV2 {
        version: 2,
        tabs: workspace_tab_entries(app),
        active_path: active_workspace_tab_path(app),
        expanded_directories: expanded_workspace_directories(app),
        groups: app.state.document.tab_groups.clone(),
    };
    (state_key, state)
}

fn workspace_tab_entries(app: &KatanaApp) -> Vec<WorkspaceTabEntry> {
    app.state
        .document
        .open_documents
        .iter()
        .filter(|d| !d.path.display().to_string().starts_with("Katana://"))
        .map(|d| WorkspaceTabEntry {
            path: d.path.display().to_string(),
            pinned: d.is_pinned,
        })
        .collect()
}

fn active_workspace_tab_path(app: &KatanaApp) -> Option<String> {
    app.state
        .document
        .active_document()
        .map(|d| d.path.display().to_string())
}

fn expanded_workspace_directories(app: &KatanaApp) -> std::collections::HashSet<String> {
    app.state
        .workspace
        .expanded_directories
        .iter()
        .map(|p| p.display().to_string())
        .collect()
}

fn queue_workspace_tab_state(app: &mut KatanaApp, state_key: &str, state: WorkspaceTabSessionV2) {
    match serde_json::to_string(&state) {
        Ok(json) => {
            if let Err(e) = app
                .state
                .config
                .settings
                .enqueue_save_workspace_state(Some(state_key), Some(&json))
            {
                tracing::warn!("Failed to queue workspace state: {}", e);
                app.state.config.workspace_save_error = Some(e.to_string());
            }
        }
        Err(e) => tracing::warn!("Failed to serialize tab state: {}", e),
    }
}
