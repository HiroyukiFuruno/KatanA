use super::types::*;
use crate::settings::*;

mod extension_options;
mod visible_extensions;

impl WorkspaceTabOps {
    pub(crate) fn render_workspace_tab(ui: &mut egui::Ui, state: &mut crate::app_state::AppState) {
        let workspace_msgs = &crate::i18n::I18nOps::get().settings.workspace;

        SettingsOps::section_header(ui, &workspace_msgs.max_depth);
        let mut max_depth = state.config.settings.settings().workspace.max_depth;
        let slider = egui::Slider::new(&mut max_depth, 1..=100);
        if SettingsOps::add_styled_slider(ui, slider).changed() {
            state.config.settings.settings_mut().workspace.max_depth = max_depth;
            let _ = state.config.try_save_settings();
        }

        ui.add_space(SECTION_SPACING);
        Self::ignored_directories(ui, state, workspace_msgs);
        ui.add_space(SECTION_SPACING);
        Self::drawio_mount(ui, state, workspace_msgs);
        ui.add_space(SECTION_SPACING);
        Self::workspace_tabs(ui, state, workspace_msgs);
        ui.add_space(SECTION_SPACING);
        Self::extension_options(ui, state, workspace_msgs);
        Self::extensionless_excludes(ui, state, workspace_msgs);
        super::workspace_modal::WorkspaceModalOps::render_no_extension_warning_modal(
            ui,
            state,
            workspace_msgs,
        );
    }
    fn ignored_directories(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        workspace_msgs: &crate::i18n::SettingsWorkspaceMessages,
    ) {
        SettingsOps::section_header(ui, &workspace_msgs.ignored_directories);
        let mut ignored = state
            .config
            .settings
            .settings()
            .workspace
            .ignored_directories
            .clone();
        if LayoutTabOps::render_string_list_editor(ui, &mut ignored) {
            state
                .config
                .settings
                .settings_mut()
                .workspace
                .ignored_directories = ignored;
            let _ = state.config.try_save_settings();
        }
        ui.label(
            egui::RichText::new(&workspace_msgs.ignored_directories_hint)
                .weak()
                .size(HINT_FONT_SIZE),
        );
    }
    fn drawio_mount(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        workspace_msgs: &crate::i18n::SettingsWorkspaceMessages,
    ) {
        let mut drawio = state
            .config
            .settings
            .settings()
            .workspace
            .enable_drawio_mount;
        if ui
            .add(crate::widgets::LabeledToggle::new(
                &workspace_msgs.enable_drawio_mount,
                &mut drawio,
            ))
            .changed()
        {
            state
                .config
                .settings
                .settings_mut()
                .workspace
                .enable_drawio_mount = drawio;
            let _ = state.config.try_save_settings();
        }
    }
    fn workspace_tabs(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        workspace_msgs: &crate::i18n::SettingsWorkspaceMessages,
    ) {
        let mut open_workspace_in_tabs = state
            .config
            .settings
            .settings()
            .workspace
            .open_workspace_in_tabs;
        if ui
            .add(crate::widgets::LabeledToggle::new(
                &workspace_msgs.open_workspace_in_tabs,
                &mut open_workspace_in_tabs,
            ))
            .changed()
        {
            state
                .config
                .settings
                .settings_mut()
                .workspace
                .open_workspace_in_tabs = open_workspace_in_tabs;
            let _ = state.config.try_save_settings();
        }
    }
}
