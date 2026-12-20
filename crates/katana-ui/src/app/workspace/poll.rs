use super::*;

use crate::shell::ExplorerLoadMessage;
pub(super) fn handle_refresh_explorer(app: &mut KatanaApp) {
    let Some(workspace) = &app.state.workspace.data else {
        return;
    };
    let root = workspace.root.clone();
    app.state.workspace.is_loading = true;
    let (tx, rx) = std::sync::mpsc::channel();
    app.explorer_rx = Some(rx);
    if let Some(token) = &app.state.workspace.cancel_token {
        token.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let new_token = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    app.state.workspace.cancel_token = Some(new_token.clone());
    spawn_explorer_refresh(root, tx, new_token, app);
}

fn spawn_explorer_refresh(
    root: std::path::PathBuf,
    tx: std::sync::mpsc::Sender<ExplorerLoadMessage>,
    token: std::sync::Arc<std::sync::atomic::AtomicBool>,
    app: &KatanaApp,
) {
    let settings = app.state.config.settings.settings().workspace.clone();
    let visible_exts = super::WorkspaceExtensionPolicy::effective(&settings);
    let in_memory_dirs = app.state.workspace.in_memory_dirs.clone();
    std::thread::spawn(move || {
        let fs = katana_platform::FilesystemService::new();
        let result = fs.open_workspace(
            &root,
            &settings.ignored_directories,
            settings.max_depth,
            &visible_exts,
            &settings.extensionless_excludes,
            token,
            &in_memory_dirs,
        );
        let _ = tx.send((ExplorerLoadType::Refresh, root, result));
    });
}

pub(super) fn poll_explorer_load(app: &mut KatanaApp, ctx: &egui::Context) {
    const WORKSPACE_LOAD_POLL_INTERVAL_MS: u64 = 50;

    if let Some(rx) = &app.explorer_rx {
        let recv_result = rx.try_recv();
        let done =
            handle_explorer_load_result(app, ctx, recv_result, WORKSPACE_LOAD_POLL_INTERVAL_MS);
        if done {
            app.explorer_rx = None;
        }
    }
    if app.presentation.needs_changelog_display
        && !app.state.workspace.is_loading
        && app.explorer_rx.is_none()
        && matches!(app.pending_action, AppAction::None)
    {
        app.presentation.needs_changelog_display = false;
        app.pending_action = AppAction::ShowReleaseNotes;
    }
}

fn handle_explorer_load_result(
    app: &mut KatanaApp,
    ctx: &egui::Context,
    recv_result: Result<ExplorerLoadMessage, std::sync::mpsc::TryRecvError>,
    poll_interval_ms: u64,
) -> bool {
    match recv_result {
        Ok((load_type, path, Ok(ws))) => handle_successful_load(app, load_type, path, ws),
        Ok((_load_type, _path, Err(error))) => handle_failed_load(app, error),
        Err(std::sync::mpsc::TryRecvError::Empty) => {
            ctx.request_repaint_after(std::time::Duration::from_millis(poll_interval_ms));
            false
        }
        Err(_) => {
            app.state.workspace.is_loading = false;
            true
        }
    }
}

fn handle_successful_load(
    app: &mut KatanaApp,
    load_type: ExplorerLoadType,
    path: std::path::PathBuf,
    workspace: katana_core::workspace::Workspace,
) -> bool {
    app.state.workspace.is_loading = false;
    match load_type {
        ExplorerLoadType::Open => {
            open::WorkspaceOpenHandlersOps::finish_open_explorer(app, path, workspace);
        }
        ExplorerLoadType::Refresh => {
            app.state.workspace.set_data(Some(workspace));
            app.state.search.clear_workspace_scoped_results();
        }
    }
    true
}

fn handle_failed_load(app: &mut KatanaApp, error: katana_core::workspace::WorkspaceError) -> bool {
    app.state.workspace.is_loading = false;
    let error = error.to_string();
    app.state.layout.status_message = Some((
        crate::i18n::I18nOps::tf(
            &crate::i18n::I18nOps::get().status.cannot_open_workspace,
            &[("error", error.as_str())],
        ),
        crate::app_state::StatusType::Error,
    ));
    true
}
