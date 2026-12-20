use crate::app::*;
use crate::app_state::AppAction;
use crate::shell::KatanaApp;
use crate::shell_ui::ShellUiOps;
use eframe::egui;

mod theme;
impl KatanaApp {
    /// Per-frame state updates and rendering prerequisites.
    pub(super) fn poll_and_prepare(
        &mut self,
        ctx: &egui::Context,
    ) -> katana_platform::theme::ThemeColors {
        let _frame_timing =
            crate::document_ui_perf::DocumentUiPerf::begin("frame_prepare", None, false);

        self.poll_settings(ctx);
        if self.presentation.needs_splash {
            self.presentation.splash_start = Some(std::time::Instant::now());
            self.presentation.needs_splash = false;
        }

        self.tick_auto_save();
        self.tick_auto_refresh(ctx);
        self.sync_html_preview_observer();
        self.tick_pending_html_preview_refresh();
        self.poll_html_preview_observer();

        let theme_colors = self.prepare_appearance(ctx);
        self.poll_documents(ctx);
        self.poll_background_tasks(ctx);
        self.dispatch_frame_action(ctx);
        theme_colors
    }
    fn poll_settings(&mut self, ctx: &egui::Context) {
        const POLL_MS: u64 = 100;
        self.state.config.poll_queued_save_error();
        self.state.global_workspace.poll_reload();
        if self.state.config.queued_save_pending()
            || self.state.global_workspace.persistence_pending()
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(POLL_MS));
        }
        if let Some(error) = self.state.global_workspace.take_pending_save_error() {
            tracing::error!("Queued workspace save failed: {error}");
            self.state.config.workspace_save_error = Some(error);
        }
        if self.state.config.workspace_save_error.is_some()
            && self.state.global_workspace.save_succeeded()
            && self.state.config.settings.workspace_save_succeeded()
        {
            self.state.config.workspace_save_error = None;
        }
    }
    fn prepare_appearance(&mut self, ctx: &egui::Context) -> katana_platform::theme::ThemeColors {
        let theme_colors = self
            .state
            .config
            .settings
            .settings()
            .effective_theme_colors();
        if self.presentation.cached_theme.as_ref() != Some(&theme_colors) {
            self.apply_theme(ctx, &theme_colors);
        }

        let font_size = self.state.config.settings.settings().clamped_font_size();
        if self.presentation.cached_font_size != Some(font_size) {
            crate::theme_bridge::ThemeBridgeOps::apply_font_size(ctx, font_size);
            self.presentation.cached_font_size = Some(font_size);
        }

        let font_family = self.state.config.settings.settings().font.family.clone();
        if self.presentation.cached_font_family.as_deref() != Some(&font_family) {
            crate::theme_bridge::ThemeBridgeOps::apply_font_family(ctx, &font_family);
            self.presentation.cached_font_family = Some(font_family);
        }

        theme_colors
    }
    fn poll_documents(&mut self, ctx: &egui::Context) {
        self.handle_shortcuts(ctx);
        super::dropped_files::DroppedFileOps::queue(self, ctx);
        self.poll_explorer_load(ctx);

        if let Some(path) = self.pending_document_loads.pop_front() {
            let timing_path =
                crate::document_ui_perf::DocumentUiPerf::enabled().then(|| path.clone());
            let _timing = crate::document_ui_perf::DocumentUiPerf::begin(
                "deferred_document_open",
                timing_path.as_deref(),
                true,
            );
            self.handle_select_document(path, false);
            ctx.request_repaint();
        }
    }
    fn poll_background_tasks(&mut self, ctx: &egui::Context) {
        self.tick_update_check(ctx);
        self.poll_update_install(ctx);
        self.poll_update_check(ctx);
        self.poll_changelog(ctx);
        self.poll_export(ctx);
        self.poll_linter_docs(ctx);
        self.poll_url_source(ctx);
        self.poll_html_browser_navigation(ctx);
        self.tick_diagnostics(ctx);
    }
    fn dispatch_frame_action(&mut self, ctx: &egui::Context) {
        let editor_focused = matches!(
            crate::state::shortcut_context::ShortcutContextResolver::resolve(&self.state, ctx),
            crate::state::shortcut_context::ShortcutContext::Editor
        );
        crate::native_menu::NativeMenuOps::update_availability(&self.state, editor_focused);
        let native_action = crate::native_menu::NativeMenuOps::poll(ShellUiOps::open_folder_dialog);
        if !matches!(native_action, AppAction::None) {
            self.pending_action = native_action;
        }

        let action = self.take_action();
        crate::views::panels::preview::PreviewLogicOps::invalidate_preview_image_cache(
            ctx, &action,
        );
        self.process_action(ctx, action);
    }

    pub(crate) fn update_file_dialog(&mut self, ctx: &egui::Context) {
        self.file_dialog.update(ctx);

        if let Some(path) = self.file_dialog.take_picked()
            && let Some(action) = self.pending_dialog_action.take()
        {
            self.handle_file_dialog_action(ctx, path, action);
        }
    }

    fn tick_diagnostics(&mut self, ctx: &egui::Context) {
        const DIAGNOSTICS_DEBOUNCE_MS: u128 = 500;
        if let Some(last) = self.state.diagnostics.last_buffer_update {
            let elapsed = last.elapsed().as_millis();
            if elapsed > DIAGNOSTICS_DEBOUNCE_MS {
                self.state.diagnostics.last_buffer_update = None;
                if matches!(self.pending_action, crate::app_state::AppAction::None) {
                    self.pending_action = crate::app_state::AppAction::RefreshDiagnostics;
                }
            } else {
                let remaining = (DIAGNOSTICS_DEBOUNCE_MS - elapsed) as u64;
                ctx.request_repaint_after(std::time::Duration::from_millis(remaining));
            }
        }
    }
}

#[cfg(test)]
#[path = "shell_ui_update_keyboard_focus_tests.rs"]
mod keyboard_focus_tests;
