use super::*;

impl KatanaApp {
    pub(super) fn route_help(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::OpenHelpDemo => self.handle_action_open_help_demo(),
            AppAction::OpenWelcomeScreen => self.handle_action_open_welcome_screen(),
            AppAction::OpenUserGuide => self.handle_action_open_user_guide(),
            AppAction::OpenGitHub => {
                let _ = open::that(crate::about_info::APP_REPOSITORY);
            }
            AppAction::OpenOfficialWebsite => {
                let _ = open::that(crate::about_info::APP_WEBSITE_URL);
            }
            AppAction::SwitchDemoLanguage(lang) => self.handle_action_switch_demo_lang(&lang),
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_authoring(&mut self, action: AppAction) -> Option<AppAction> {
        match action {
            AppAction::AuthorMarkdown(op) => self.handle_action_author_markdown(op),
            AppAction::IngestImageFile => self.handle_action_ingest_image_file(),
            AppAction::IngestClipboardImage => self.handle_action_ingest_clipboard_image(),
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_application_lifecycle(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::Quit => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            AppAction::None => {}
            AppAction::StartUpdateDownload => self.handle_action_install_update(),
            AppAction::InstallUpdate => self.handle_action_install_update(),
            AppAction::InstallUpdateAndRestart => {
                self.handle_update_relaunch(ctx);
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_document_tools(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::DocSearchQueryChanged => self.handle_action_doc_search_changed(),
            AppAction::DocSearchNext => self.handle_action_doc_search_next(ctx),
            AppAction::DocSearchPrev => self.handle_action_doc_search_prev(ctx),
            AppAction::ToggleProblemsPanel => self.state.diagnostics.is_panel_open ^= true,
            AppAction::RefreshDiagnostics => self.handle_action_refresh_diagnostics(),
            AppAction::FormatMarkdownFile(path) => {
                self.handle_action_format_markdown_file(ctx, path)
            }
            AppAction::FormatWorkspaceMarkdown(root) => {
                self.handle_action_format_workspace_markdown(ctx, root)
            }
            AppAction::ToggleExplorerFilter => {
                let current = self.state.search.filter_enabled;
                self.state.search.filter_enabled = !current;
                if !current {
                    ctx.memory_mut(|m| {
                        m.data
                            .insert_temp(egui::Id::new("filter_newly_enabled"), true)
                    });
                }
            }
            other => return Some(other),
        }
        None
    }

    pub(super) fn route_zoom_and_tabs(
        &mut self,
        ctx: &egui::Context,
        action: AppAction,
    ) -> Option<AppAction> {
        match action {
            AppAction::SelectNextTab => self.handle_action_next_tab(),
            AppAction::SelectPrevTab => self.handle_action_prev_tab(),
            AppAction::ZoomIn => {
                const ZOOM_STEP: f32 = 0.1;
                let current = ctx.zoom_factor();
                ctx.set_zoom_factor(current + ZOOM_STEP);
            }
            AppAction::ZoomOut => {
                const ZOOM_STEP: f32 = 0.1;
                const ZOOM_MIN: f32 = 0.2;
                let current = ctx.zoom_factor();
                if current > ZOOM_MIN {
                    ctx.set_zoom_factor(current - ZOOM_STEP);
                }
            }
            other => return Some(other),
        }
        None
    }
}
