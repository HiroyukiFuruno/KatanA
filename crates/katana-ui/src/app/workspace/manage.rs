use super::*;

const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

pub(super) fn compute_workspace_hash(path_str: &str) -> String {
    let mut s = path_str.to_string();
    if s.ends_with('/') || s.ends_with('\\') {
        s.pop();
    }
    let mut hash: u64 = FNV_OFFSET_BASIS;
    for b in s.bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{:x}", hash)
}

pub(super) fn remove_workspace(app: &mut KatanaApp, path: &str) {
    let global_state = app.state.global_workspace.state_mut();
    global_state.persisted.retain(|p| p != path);
    global_state.histories.retain(|p| p != path);
    global_state.open_workspace_tabs.retain(|p| p != path);
    if global_state.active_workspace.as_deref() == Some(path) {
        global_state.active_workspace = global_state.open_workspace_tabs.first().cloned();
    }
    let _ = app.state.global_workspace.save();

    let settings = app.state.config.settings.settings_mut();

    /* WHY: Check if the current workspace was removed */
    if let Some(ref current) = settings.workspace.last_workspace
        && current == path
    {
        /* WHY: Unset the last workspace since it was removed */
        settings.workspace.last_workspace = None;
        /* WHY: Also reset tree structures since we have no open workspace */
        app.state.workspace.set_data(None);
    }

    if let Err(e) = app.state.config.settings.save() {
        tracing::error!("Failed to save settings: {}", e);
    }
}

pub(super) fn handle_remove_explorer(app: &mut KatanaApp, path: String) {
    let no_persisted_left = deregister_workspace_from_global_state(app, &path);
    clear_last_workspace_setting(app, &path);
    if should_close_removed_workspace(app, &path, no_persisted_left) {
        app.pending_action = crate::app_state::AppAction::CloseWorkspace;
    }
    set_remove_workspace_status(app, &path);
}

fn deregister_workspace_from_global_state(app: &mut KatanaApp, path: &str) -> bool {
    let global_state = app.state.global_workspace.state_mut();
    /* WHY: 最近のワークスペースから開き直せるように履歴は残す。 */
    global_state.persisted.retain(|p| p != path);
    global_state.open_workspace_tabs.retain(|p| p != path);
    if global_state.active_workspace.as_deref() == Some(path) {
        global_state.active_workspace = global_state.open_workspace_tabs.first().cloned();
    }
    let no_persisted_left = global_state.persisted.is_empty();
    let _ = app.state.global_workspace.save();
    no_persisted_left
}

fn clear_last_workspace_setting(app: &mut KatanaApp, path: &str) {
    let settings = app.state.config.settings.settings_mut();
    if settings.workspace.last_workspace.as_deref() == Some(path) {
        settings.workspace.last_workspace = None;
    }
}

fn should_close_removed_workspace(app: &KatanaApp, path: &str, no_persisted_left: bool) -> bool {
    let is_current_open = app
        .state
        .workspace
        .data
        .as_ref()
        .is_some_and(|ws| ws.root.to_string_lossy() == path);
    is_current_open || no_persisted_left
}

fn set_remove_workspace_status(app: &mut KatanaApp, path: &str) {
    if !app.state.config.try_save_settings() {
        tracing::warn!("Failed to save settings after removing workspace");
        app.state.layout.status_message = Some((
            crate::i18n::I18nOps::get()
                .status
                .error_save_settings
                .clone(),
            crate::app_state::StatusType::Error,
        ));
    } else {
        app.state.layout.status_message = Some((
            crate::i18n::I18nOps::tf(
                &crate::i18n::I18nOps::get().status.removed_workspace,
                &[("path", path)],
            ),
            crate::app_state::StatusType::Success,
        ));
    }
}

pub(super) fn handle_remove_workspace_history(app: &mut KatanaApp, path: String) {
    /* WHY: Only deregister from `histories`. `persisted` is not affected. */
    let global_state = app.state.global_workspace.state_mut();
    global_state.histories.retain(|p| p != &path);
    if let Err(e) = app.state.global_workspace.save() {
        tracing::warn!(
            "Failed to save global workspace state after deregistering history: {}",
            e
        );
    }
}

pub(super) fn save_workspace_state(app: &mut KatanaApp) {
    super::persistence::save_workspace_state(app);
}
