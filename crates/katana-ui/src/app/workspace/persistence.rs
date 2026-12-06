use super::manage::compute_workspace_hash;
use super::*;

#[cfg(test)]
mod tests;

pub(super) fn save_workspace_state(app: &mut KatanaApp) {
    let idx = app.state.document.active_doc_idx;
    let open_tabs: Vec<String> = app
        .state
        .document
        .open_documents
        .iter()
        .map(|d| d.path.display().to_string())
        .filter(|p| !p.starts_with("Katana://"))
        .collect();
    let settings = app.state.config.settings.settings_mut();
    settings.workspace.open_tabs = open_tabs.clone();
    settings.workspace.active_tab_idx = idx;
    let ws = match app.state.workspace.data.as_ref() {
        Some(ws) if !app.state.workspace.is_temporary_root(&ws.root) => ws,
        other => {
            let reason = if other.is_some() {
                "Failed to queue temporary workspace settings"
            } else {
                "Failed to queue workspace tab state"
            };
            if let Err(e) = app
                .state
                .config
                .settings
                .enqueue_save_workspace_state(None, None)
            {
                tracing::warn!("{reason}: {e}");
                app.state.config.workspace_save_error = Some(e.to_string());
            }
            return;
        }
    };
    {
        let root = ws.root.display().to_string();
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
    let state_key = compute_workspace_hash(&ws.root.to_string_lossy());
    let expanded: std::collections::HashSet<String> = app
        .state
        .workspace
        .expanded_directories
        .iter()
        .map(|p| p.display().to_string())
        .collect();
    let tabs_v2: Vec<WorkspaceTabEntry> = app
        .state
        .document
        .open_documents
        .iter()
        .filter(|d| !d.path.display().to_string().starts_with("Katana://"))
        .map(|d| WorkspaceTabEntry {
            path: d.path.display().to_string(),
            pinned: d.is_pinned,
        })
        .collect();
    let active_path = app
        .state
        .document
        .active_document()
        .map(|d| d.path.display().to_string());
    let state = WorkspaceTabSessionV2 {
        version: 2,
        tabs: tabs_v2,
        active_path,
        expanded_directories: expanded,
        groups: app.state.document.tab_groups.clone(),
    };
    match serde_json::to_string(&state) {
        Ok(json) => {
            if let Err(e) = app
                .state
                .config
                .settings
                .enqueue_save_workspace_state(Some(&state_key), Some(&json))
            {
                tracing::warn!("Failed to queue workspace state: {}", e);
                app.state.config.workspace_save_error = Some(e.to_string());
            }
        }
        Err(e) => tracing::warn!("Failed to serialize tab state: {}", e),
    }
}
