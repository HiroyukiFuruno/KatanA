use super::types::*;
use crate::app::action::ActionOps;
use crate::app_state::AppAction;
use crate::shell::KatanaApp;
use eframe::egui;

impl<'a> MainPanels<'a> {
    pub fn new(
        app: &'a mut KatanaApp,
        theme_colors: &'a katana_platform::theme::ThemeColors,
    ) -> Self {
        Self { app, theme_colors }
    }

    pub fn show(self, ui: &mut egui::Ui) {
        let app = self.app;
        Self::render_status_and_panels(ui, app, self.theme_colors);
    }

    fn render_status_and_panels(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        theme_colors: &katana_platform::theme::ThemeColors,
    ) {
        Self::render_status_section(ui, app);
        Self::render_frame_panels(ui, app, theme_colors);
    }

    fn render_status_section(ui: &mut egui::Ui, app: &mut KatanaApp) {
        let export_filenames = app
            .export_tasks
            .iter()
            .map(|t| t.filename.clone())
            .collect::<Vec<_>>();
        let mut resolved_status_ref = app.state.layout.status_message.as_ref();
        let settings_err_tuple = app
            .state
            .config
            .workspace_save_error
            .as_ref()
            .or(app.state.config.settings_save_error.as_ref())
            .map(|err| (err.clone(), crate::app_state::StatusType::Error));
        if let Some(ref tuple) = settings_err_tuple {
            resolved_status_ref = Some(tuple);
        }
        if let Some(action) = Self::render_status_bar(
            ui,
            resolved_status_ref,
            &export_filenames,
            app.state.is_dirty(),
            app.state.status_bar_problem_count(),
        ) {
            app.pending_action = action;
        }
        crate::views::panels::problems::ProblemsPanel::new(&mut app.state, &mut app.pending_action)
            .show(ui);
    }

    fn render_frame_panels(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        theme_colors: &katana_platform::theme::ThemeColors,
    ) {
        WindowTitle::new(app).show(ui);
        GlobalMenuBar::new(app).show(ui);
        TitleBar::new(app, theme_colors).show(ui);
        WorkspaceToolbar::new(app).show(ui);
        ExplorerSidebar::new(app).show(ui);
        TabToolbar::new(app).show(ui);
        CentralContent::new(app).show(ui);
    }

    fn render_status_bar(
        ui: &mut egui::Ui,
        resolved_status: Option<&(String, crate::app_state::StatusType)>,
        export_filenames: &[String],
        is_dirty: bool,
        total_problems: usize,
    ) -> Option<crate::app_state::AppAction> {
        let mut out_action = None;
        egui::Panel::bottom("status_bar").show_inside(ui, |ui| {
            let action =
                crate::views::top_bar::StatusBar::new(resolved_status, is_dirty, export_filenames)
                    .show(ui, total_problems);

            if let Some(a) = action {
                out_action = Some(a);
            }
        });
        out_action
    }
}

impl AppFrameOps {
    pub(crate) fn intercept_url_commands(ctx: &egui::Context, app: &mut KatanaApp) {
        let commands = ctx.output_mut(|o| std::mem::take(&mut o.commands));
        let mut unprocessed_commands = Vec::new();

        for cmd in commands {
            if let Some(cmd) = Self::process_url_command(ctx, app, cmd) {
                unprocessed_commands.push(cmd);
            }
        }
        ctx.output_mut(|o| o.commands.extend(unprocessed_commands));
    }

    fn process_url_command(
        ctx: &egui::Context,
        app: &mut KatanaApp,
        cmd: egui::OutputCommand,
    ) -> Option<egui::OutputCommand> {
        let egui::OutputCommand::OpenUrl(open) = &cmd else {
            return Some(cmd);
        };
        let url = &open.url;
        if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:") {
            return Some(cmd);
        }
        if let Some(lang) = url.strip_prefix("Katana://Command/SwitchDemoLanguage?lang=") {
            app.process_action(ctx, AppAction::SwitchDemoLanguage(lang.to_string()));
            return None;
        }
        if url.starts_with("Katana://") {
            app.process_action(
                ctx,
                AppAction::SelectDocument(std::path::PathBuf::from(url)),
            );
            return None;
        }
        let mut path = std::path::PathBuf::from(url);
        if path.is_relative()
            && let Some(parent) = app
                .state
                .active_document()
                .and_then(|doc| doc.path.parent())
        {
            path = parent.join(path);
        }
        app.process_action(ctx, AppAction::SelectDocument(path));
        None
    }
}
