pub(super) struct MarkdownDiagnosticsOps;

impl MarkdownDiagnosticsOps {
    pub(super) fn refresh_if_stale(
        state: &mut crate::app_state::AppState,
        path: std::path::PathBuf,
        content: &str,
    ) {
        Self::refresh_diagnostics(state, path, content, true);
    }

    pub(super) fn refresh(
        state: &mut crate::app_state::AppState,
        path: std::path::PathBuf,
        content: &str,
    ) {
        Self::refresh_diagnostics(state, path, content, false);
    }

    fn refresh_diagnostics(
        state: &mut crate::app_state::AppState,
        path: std::path::PathBuf,
        content: &str,
        skip_if_current: bool,
    ) {
        let options =
            crate::linter_options_bridge::MarkdownLinterOptionsBridgeOps::load_effective_options_for_content(
                state,
                path.as_path(),
                content,
            );
        let diagnostic_context_hash =
            crate::linter_diagnostic_context::LinterDiagnosticContextOps::hash(state, &options);
        if skip_if_current
            && state
                .diagnostics
                .is_current_for_context(&path, content, diagnostic_context_hash)
        {
            return;
        }
        let diagnostics =
            crate::linter_bridge::MarkdownLinterBridgeOps::evaluate_document_with_options(
                state,
                path.as_path(),
                content,
                options,
            );
        state.diagnostics.update_diagnostics_for_context(
            path,
            content,
            diagnostic_context_hash,
            diagnostics,
        );
    }
}
