use super::types::*;
use crate::app_state::{AppAction, SettingsTab};
use crate::preview_pane::PreviewPane;
use eframe::egui;

impl<'a> SettingsWindow<'a> {
    pub fn new(
        state: &'a mut crate::app_state::AppState,
        preview_pane: &'a mut PreviewPane,
    ) -> Self {
        Self {
            state,
            preview_pane,
        }
    }

    pub fn show(self, ctx: &egui::Context) -> Option<AppAction> {
        let Self {
            state,
            preview_pane,
        } = self;

        if !state.layout.show_settings {
            return None;
        }

        let mut triggered_action = None;
        Self::prepare_preview(preview_pane);
        let mut open = state.layout.show_settings;
        egui::Window::new(crate::i18n::I18nOps::get().settings.title.clone())
            .open(&mut open)
            .fixed_size(Self::window_size())
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_min_size(Self::window_size());
                Self::navigation(ui, state);
                Self::preview(ui, state, preview_pane);
                Self::form(ui, state, &mut triggered_action);
                state.config.settings_tree_force_open = None;
            });
        state.layout.show_settings = open;
        triggered_action
    }
    fn window_size() -> egui::Vec2 {
        egui::vec2(
            SETTINGS_WINDOW_DEFAULT_WIDTH,
            SETTINGS_WINDOW_DEFAULT_HEIGHT,
        )
    }
    fn prepare_preview(preview_pane: &mut PreviewPane) {
        if preview_pane.sections.is_empty() {
            preview_pane.update_markdown_sections(
                SAMPLE_MARKDOWN,
                std::path::Path::new("/settings-preview.md"),
            );
        }
    }
    fn navigation(ui: &mut egui::Ui, state: &mut crate::app_state::AppState) {
        egui::Panel::left("settings_left_panel")
            .resizable(false)
            .min_size(SETTINGS_SIDE_PANEL_DEFAULT_WIDTH)
            .max_size(SETTINGS_SIDE_PANEL_DEFAULT_WIDTH)
            .show_inside(ui, |ui| {
                crate::widgets::AlignCenter::new()
                    .shrink_to_fit(true)
                    .content(|ui| Self::tree_controls(ui, state))
                    .show(ui);
                const TAB_SPACING: f32 = 4.0;
                ui.add_space(TAB_SPACING);
                ui.separator();

                egui::ScrollArea::vertical()
                    .id_salt("settings_nav_scroll")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        SettingsOps::render_settings_tree(ui, state);
                    });
            });
    }
    fn tree_controls(ui: &mut egui::Ui, state: &mut crate::app_state::AppState) {
        const TAB_SPACING: f32 = 4.0;
        ui.add_space(TAB_SPACING);
        let action = &crate::i18n::I18nOps::get().action;
        for (icon, label, open) in [
            (crate::Icon::ExpandAll, &action.expand_all, true),
            (crate::Icon::CollapseAll, &action.collapse_all, false),
        ] {
            if ui
                .add(icon.button(ui, crate::icon::IconSize::Small))
                .on_hover_text(label)
                .clicked()
            {
                state.config.settings_tree_force_open = Some(open);
            }
        }
    }
    fn preview(
        ui: &mut egui::Ui,
        state: &crate::app_state::AppState,
        preview_pane: &mut PreviewPane,
    ) {
        let show_preview = matches!(
            state.config.active_settings_tab,
            SettingsTab::Theme | SettingsTab::Font | SettingsTab::Layout
        );

        if show_preview {
            egui::Panel::right("settings_right_panel")
                .resizable(false)
                .min_size(SETTINGS_PREVIEW_PANEL_DEFAULT_WIDTH)
                .max_size(SETTINGS_PREVIEW_PANEL_DEFAULT_WIDTH)
                .show_inside(ui, |ui| {
                    SettingsOps::section_header(
                        ui,
                        &crate::i18n::I18nOps::get().settings.preview.title,
                    );
                    preview_pane.show(ui);
                });
        }
    }
    fn form(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        triggered_action: &mut Option<AppAction>,
    ) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let title =
                super::settings_helpers::active_tab_title(&state.config.active_settings_tab);
            SettingsOps::section_header(ui, &title);

            match state.config.active_settings_tab {
                SettingsTab::Icons => {
                    crate::settings::tabs::IconsTabOps::render_icons_tab(ui, state)
                }
                _ => {
                    egui::ScrollArea::vertical()
                        .id_salt("settings_form_scroll")
                        .auto_shrink(false)
                        .show(ui, |ui| {
                            egui::Frame::NONE
                                .inner_margin(INNER_MARGIN)
                                .show(ui, |ui| Self::tab(ui, state, triggered_action));
                        });
                }
            }
        });
    }
    fn tab(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        triggered_action: &mut Option<AppAction>,
    ) {
        use crate::settings::tabs::*;
        match state.config.active_settings_tab {
            SettingsTab::Theme => ThemeTabOps::render_theme_tab(ui, state),
            SettingsTab::Font => FontTabOps::render_font_tab(ui, state),
            SettingsTab::Layout => LayoutTabOps::render_layout_tab(ui, state),
            SettingsTab::Workspace => WorkspaceTabOps::render_workspace_tab(ui, state),
            SettingsTab::Updates => {
                *triggered_action = UpdatesTabOps::render_updates_tab(ui, state)
            }
            SettingsTab::Behavior => {
                *triggered_action = BehaviorTabOps::render_behavior_tab(ui, state)
            }
            SettingsTab::Shortcuts => ShortcutsTabOps::render_shortcuts_tab(ui, state),
            SettingsTab::Linter => {
                if let Some(action) = LinterTabOps::render_linter_tab(ui, state) {
                    *triggered_action = Some(action);
                }
            }
            _ => {}
        }
    }
}
