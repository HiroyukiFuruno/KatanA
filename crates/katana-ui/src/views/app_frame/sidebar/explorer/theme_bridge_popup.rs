use crate::shell::KatanaApp;

/* WHY: Implementation of sidebar popups using foreground areas for zero layout impact. */
impl crate::views::app_frame::types::ExplorerSidebar<'_> {
    pub(crate) fn render_rail_popup(ui: &mut eframe::egui::Ui, app: &mut KatanaApp) {
        let Some(active) = app.state.layout.active_rail_popup else {
            return;
        };
        let rail_width =
            crate::shell::SIDEBAR_COLLAPSED_TOGGLE_WIDTH + crate::shell::ACTIVITY_RAIL_PADDING;
        let anchor_y = Self::popup_anchor_y(ui, active);
        let area_id = eframe::egui::Id::new("rail_popup");
        let animation =
            ui.ctx()
                .animate_bool_with_time(area_id, true, crate::shell::RAIL_POPUP_ANIMATION_TIME);
        if animation <= 0.0 {
            return;
        }
        let area_resp =
            Self::render_popup_area(ui, app, active, rail_width, anchor_y, area_id, animation);
        crate::widgets::InteractionFacade::consume_rect(
            ui,
            "rail_popup_input_blocker",
            area_resp.response.rect,
        );
        Self::close_popup_outside(ui, area_id, area_resp.response.rect, rail_width);
    }

    fn popup_anchor_y(ui: &eframe::egui::Ui, active: crate::state::layout::RailPopup) -> f32 {
        match active {
            crate::state::layout::RailPopup::Search => {
                crate::shell::ACTIVITY_RAIL_PADDING + crate::shell::RAIL_POPUP_Y_OFFSET_SEARCH
            }
            crate::state::layout::RailPopup::History => {
                ui.max_rect().bottom() - crate::shell::RAIL_POPUP_Y_OFFSET_HISTORY
            }
            crate::state::layout::RailPopup::AddWorkspace => {
                crate::shell::RAIL_POPUP_Y_OFFSET_WORKSPACE
            }
            crate::state::layout::RailPopup::Help => {
                ui.max_rect().bottom() - crate::shell::RAIL_POPUP_Y_OFFSET_HELP
            }
        }
    }

    fn render_popup_area(
        ui: &mut eframe::egui::Ui,
        app: &mut KatanaApp,
        active: crate::state::layout::RailPopup,
        rail_width: f32,
        anchor_y: f32,
        area_id: eframe::egui::Id,
        animation: f32,
    ) -> eframe::egui::InnerResponse<()> {
        eframe::egui::Area::new(area_id)
            .order(eframe::egui::Order::Foreground)
            .fixed_pos(eframe::egui::pos2(
                rail_width + crate::shell::RAIL_POPUP_MARGIN,
                anchor_y,
            ))
            .show(ui.ctx(), |ui| {
                ui.set_max_width(crate::shell::RAIL_POPUP_WIDTH);
                ui.set_max_height(crate::shell::RAIL_POPUP_HEIGHT);
                Self::render_popup_frame(ui, app, active, animation);
            })
    }

    fn render_popup_frame(
        ui: &mut eframe::egui::Ui,
        app: &mut KatanaApp,
        active: crate::state::layout::RailPopup,
        animation: f32,
    ) {
        ui.scope(|ui| {
            let mut stroke = ui.visuals().window_stroke();
            stroke.color = stroke.color.gamma_multiply(animation);
            let frame = eframe::egui::Frame::window(ui.style())
                .fill(ui.visuals().window_fill().gamma_multiply(animation))
                .stroke(stroke)
                .shadow(eframe::egui::Shadow {
                    color: crate::theme_bridge::ThemeBridgeOps::from_black_alpha(
                        (animation * crate::shell::RAIL_POPUP_SHADOW_ALPHA as f32) as u8,
                    ),
                    ..Default::default()
                })
                .inner_margin(eframe::egui::Margin::same(crate::shell::RAIL_POPUP_PADDING))
                .corner_radius(crate::shell::RAIL_POPUP_ROUNDING);
            frame.show(ui, |ui| Self::render_popup_content(ui, app, active));
        });
    }

    fn render_popup_content(
        ui: &mut eframe::egui::Ui,
        app: &mut KatanaApp,
        active: crate::state::layout::RailPopup,
    ) {
        match active {
            crate::state::layout::RailPopup::Search => {
                ui.heading(crate::i18n::I18nOps::get().search.modal_title.clone());
            }
            crate::state::layout::RailPopup::History => {
                super::history_popup::HistoryPopup::render(ui, app);
            }
            crate::state::layout::RailPopup::AddWorkspace => {
                ui.heading(
                    crate::i18n::I18nOps::get()
                        .workspace
                        .open_workspace_button
                        .clone(),
                );
            }
            crate::state::layout::RailPopup::Help => Self::render_help_popup(ui, app),
        }
    }

    fn render_help_popup(ui: &mut eframe::egui::Ui, app: &mut KatanaApp) {
        let help = &crate::i18n::I18nOps::get().help;
        ui.heading(crate::i18n::I18nOps::get().menu.help.clone());
        ui.separator();
        Self::render_help_scroll(ui, app, help);
    }

    fn render_help_scroll(
        ui: &mut eframe::egui::Ui,
        app: &mut KatanaApp,
        help: &crate::i18n::HelpMessages,
    ) {
        eframe::egui::ScrollArea::vertical().show(ui, |ui| {
            Self::render_help_sections(ui, help);
            if ui
                .button(crate::i18n::I18nOps::get().menu.check_updates.clone())
                .clicked()
            {
                app.pending_action = crate::app_state::AppAction::CheckForUpdates;
            }
        });
    }

    fn render_help_sections(ui: &mut eframe::egui::Ui, help: &crate::i18n::HelpMessages) {
        Self::render_help_section(
            ui,
            &help.section_general,
            [
                &help.shortcut_command_palette,
                &help.shortcut_search,
                &help.shortcut_sidebar,
            ],
        );
        Self::render_help_section(
            ui,
            &help.section_editor,
            [&help.shortcut_save, &help.shortcut_refresh],
        );
        Self::render_help_section(
            ui,
            &help.section_behavior,
            [
                &help.shortcut_tab_prev,
                &help.shortcut_tab_next,
                &help.shortcut_toggle_split,
                &help.shortcut_toggle_code_preview,
                &help.shortcut_toggle_slideshow,
            ],
        );
    }

    fn render_help_section<const N: usize>(
        ui: &mut eframe::egui::Ui,
        title: &str,
        shortcuts: [&str; N],
    ) {
        ui.strong(title);
        for shortcut in shortcuts {
            crate::os_command::OsCommandOps::render_shortcut_row(ui, shortcut);
        }
        ui.add_space(crate::shell::RAIL_POPUP_SPACING_LARGE);
    }

    fn close_popup_outside(
        ui: &eframe::egui::Ui,
        area_id: eframe::egui::Id,
        rect: eframe::egui::Rect,
        rail_width: f32,
    ) {
        if ui.input(|input| input.pointer.any_pressed())
            && let Some(pos) = ui.input(|input| input.pointer.interact_pos())
            && !rect.contains(pos)
            && pos.x > rail_width
        {
            eframe::egui::Popup::close_id(ui.ctx(), area_id);
        }
    }
}
