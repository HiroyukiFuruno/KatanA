use super::visible_extensions::{apply_extension_toggle, is_standard_visible_extension};
use super::*;
impl WorkspaceTabOps {
    pub(super) fn extension_options(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        workspace_msgs: &crate::i18n::SettingsWorkspaceMessages,
    ) {
        SettingsOps::section_header(ui, &workspace_msgs.visible_extensions);
        let mut extensions = state
            .config
            .settings
            .settings()
            .workspace
            .visible_extensions
            .clone();
        extensions.retain(|ext| !is_standard_visible_extension(ext));
        let changed_ext = Self::choose_extensions(ui, workspace_msgs, &mut extensions);
        if changed_ext {
            state
                .config
                .settings
                .settings_mut()
                .workspace
                .visible_extensions = extensions;
            let _ = state.config.try_save_settings();
        }
    }
    pub(super) fn extensionless_excludes(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        workspace_msgs: &crate::i18n::SettingsWorkspaceMessages,
    ) {
        let workspace = &state.config.settings.settings().workspace;
        if !workspace.visible_extensions.iter().any(String::is_empty) {
            return;
        }
        ui.add_space(SECTION_SPACING);

        SettingsOps::section_header(ui, &workspace_msgs.extensionless_excludes);
        let mut excludes = workspace.extensionless_excludes.clone();
        if LayoutTabOps::render_string_list_editor(ui, &mut excludes) {
            state
                .config
                .settings
                .settings_mut()
                .workspace
                .extensionless_excludes = excludes;
            let _ = state.config.try_save_settings();
        }
        ui.label(
            egui::RichText::new(&workspace_msgs.extensionless_excludes_hint)
                .weak()
                .size(HINT_FONT_SIZE),
        );
    }
    fn choose_extensions(
        ui: &mut egui::Ui,
        workspace_msgs: &crate::i18n::SettingsWorkspaceMessages,
        extensions: &mut Vec<String>,
    ) -> bool {
        let mut changed_ext = false;

        ui.horizontal_wrapped(|ui| {
            for ext in &["md", "markdown", "mdx", "txt", "adr", ""] {
                let label_text = if ext.is_empty() {
                    workspace_msgs.no_extension_label.as_str()
                } else {
                    *ext
                };

                let mut is_enabled = extensions.contains(&ext.to_string());
                const ALIGNMENT_OFFSET: f32 = 8.0;
                if ui
                    .add(
                        crate::widgets::LabeledToggle::new(label_text, &mut is_enabled)
                            .alignment(crate::widgets::ToggleAlignment::Attached(ALIGNMENT_OFFSET)),
                    )
                    .changed()
                {
                    changed_ext |= apply_extension_toggle(ui, ext, is_enabled, extensions);
                }
            }
        });
        changed_ext
    }
}
