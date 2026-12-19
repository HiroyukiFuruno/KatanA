use crate::app::image_document::ImageDocumentOps;
use crate::app::preview::PreviewOps;
use crate::app::workspace::manage;
use crate::app::workspace::open::registration::WorkspaceRegistrationOps;
use crate::shell::KatanaApp;

mod parsing;

pub struct WorkspaceOpenSessionOps;

impl WorkspaceOpenSessionOps {
    pub(super) fn load_active_session_document(
        app: &KatanaApp,
        path: &std::path::Path,
        pinned: bool,
    ) -> Result<katana_core::document::Document, katana_core::document::DocumentError> {
        let mut doc = ImageDocumentOps::load_or_create(&app.fs, path)?;
        doc.is_pinned = pinned;
        Ok(doc)
    }

    pub(crate) fn restore_session_tabs(
        app: &mut KatanaApp,
        path_str: &str,
    ) -> (Vec<(String, bool)>, Option<usize>) {
        let workspace_root = app.state.workspace.data.as_ref().unwrap().root.clone();
        let state_key = manage::compute_workspace_hash(&workspace_root.to_string_lossy());
        if !Self::should_restore(app) {
            return (vec![], None);
        }
        if let Some(cache_json) = Self::load_session_json(app, &workspace_root, &state_key) {
            parsing::parse_session_json(app, &cache_json)
        } else {
            Self::restore_legacy_settings(app, path_str)
        }
    }

    fn should_restore(app: &KatanaApp) -> bool {
        app.state
            .config
            .settings
            .settings()
            .workspace
            .restore_session
    }

    fn load_session_json(
        app: &mut KatanaApp,
        workspace_root: &std::path::Path,
        state_key: &str,
    ) -> Option<String> {
        let cache_key = katana_platform::cache::PersistentKey::WorkspaceTabs {
            workspace_path: workspace_root.to_path_buf(),
        }
        .to_raw_key()
        .unwrap_or_default();
        let mut state_json = app.state.config.settings.load_workspace_state(state_key);
        if state_json.is_none()
            && let Some(cached_json) = app.state.config.cache.get_persistent(&cache_key)
        {
            let _ = app
                .state
                .config
                .settings
                .save_workspace_state(state_key, &cached_json);
            state_json = Some(cached_json);
        }
        state_json
    }

    fn restore_legacy_settings(
        app: &mut KatanaApp,
        path_str: &str,
    ) -> (Vec<(String, bool)>, Option<usize>) {
        let settings = app.state.config.settings.settings_mut();
        if settings.workspace.last_workspace.as_deref() != Some(path_str) {
            return (vec![], None);
        }
        let tabs = settings
            .workspace
            .open_tabs
            .clone()
            .into_iter()
            .map(|t| (t, false))
            .collect();
        (tabs, settings.workspace.active_tab_idx)
    }

    pub(crate) fn apply_session_tabs(
        app: &mut KatanaApp,
        mut to_open: Vec<(String, bool)>,
        active_idx: Option<usize>,
        path_str: String,
    ) {
        WorkspaceRegistrationOps::sync_opened_workspace(app, &path_str);
        Self::filter_session_tabs(app, &mut to_open);
        if to_open.is_empty() {
            Self::save_session_settings(app);
            return;
        }
        Self::open_session_documents(app, &to_open, active_idx);
        Self::finalize_session_restore(app, active_idx);
        Self::save_session_settings(app);
    }

    fn filter_session_tabs(app: &mut KatanaApp, to_open: &mut Vec<(String, bool)>) {
        to_open.retain(|(p, _)| std::path::Path::new(p).exists());
        let existing: std::collections::HashSet<String> =
            to_open.iter().map(|(p, _)| p.clone()).collect();
        for group in &mut app.state.document.tab_groups {
            group.members.retain(|member| existing.contains(member));
        }
        app.state
            .document
            .tab_groups
            .retain(|group| !group.members.is_empty());
    }

    fn open_session_documents(
        app: &mut KatanaApp,
        to_open: &[(String, bool)],
        active_idx: Option<usize>,
    ) {
        let active_idx_val = active_idx.unwrap_or(0).min(to_open.len().saturating_sub(1));
        for (i, (path, pinned)) in to_open.iter().enumerate() {
            let path_buf = std::path::PathBuf::from(path);
            if i == active_idx_val {
                match Self::load_active_session_document(app, &path_buf, *pinned) {
                    Ok(doc) => app.state.document.open_documents.push(doc),
                    Err(e) => tracing::error!("Failed to load document: {}", e),
                }
            } else {
                let mut doc = katana_core::document::Document::new_empty(path_buf);
                doc.is_pinned = *pinned;
                app.state.document.open_documents.push(doc);
            }
            app.state
                .initialize_tab_split_state(std::path::PathBuf::from(path));
        }
    }

    fn finalize_session_restore(app: &mut KatanaApp, active_idx: Option<usize>) {
        if app.state.document.open_documents.is_empty() {
            return;
        }
        let idx = active_idx
            .unwrap_or(0)
            .min(app.state.document.open_documents.len() - 1);
        app.state.document.active_doc_idx = Some(idx);
        app.state.scroll.reset_for_document_change();
        app.state.toc.reset_for_document_change();
        let src = app.state.document.open_documents[idx].buffer.clone();
        let doc_path = app.state.document.open_documents[idx].path.clone();
        let concurrency = app
            .state
            .config
            .settings
            .settings()
            .performance
            .resolved_diagram_concurrency();
        app.full_refresh_preview(&doc_path, &src, false, concurrency);
        /* WHY: 復元時にも通常のオープンと同じ診断を開始する。 */
        app.pending_action = crate::app_state::AppAction::RefreshDiagnostics;
    }

    fn save_session_settings(app: &mut KatanaApp) {
        if !app.state.config.try_save_settings() {
            tracing::warn!("Failed to save settings");
        }
    }
}
