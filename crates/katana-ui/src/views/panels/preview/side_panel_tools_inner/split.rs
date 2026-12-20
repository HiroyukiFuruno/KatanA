use super::{AppAction, PreviewSidePanels, SPLIT_SECTION_SPACE};
use crate::icon::IconSize;
use crate::views::panels::preview::side_panels::LIGHT_MODE_ICON_BG;
use eframe::egui;
use katana_platform::{PaneOrder, SplitDirection};
const ICON_BTN_SIZE: f32 = 32.0;
impl<'a> PreviewSidePanels<'a> {
    pub(super) fn split_options(&mut self, ui: &mut egui::Ui) {
        let i18n = crate::i18n::I18nOps::get();
        let config_sync = self
            .app
            .state
            .config
            .settings
            .settings()
            .behavior
            .scroll_sync_enabled;
        let mut sync = self.app.state.scroll.sync_override.unwrap_or(config_sync);
        let sync_resp = ui.add(
            crate::widgets::LabeledToggle::new(
                i18n.settings.behavior.scroll_sync.clone(),
                &mut sync,
            )
            .position(crate::widgets::TogglePosition::Right)
            .alignment(crate::widgets::ToggleAlignment::SpaceBetween),
        );
        if sync_resp.changed() {
            self.app.pending_action = AppAction::ToggleScrollSync(sync);
        }

        ui.add_space(SPLIT_SECTION_SPACE);

        crate::widgets::AlignCenter::new()
            .content(|ui| self.pane_buttons(ui))
            .show(ui);
    }
    fn pane_buttons(&mut self, ui: &mut egui::Ui) {
        let dir = self.app.state.active_split_direction();
        let order = self.app.state.active_pane_order();

        let icon_bg = if ui.visuals().dark_mode {
            crate::theme_bridge::TRANSPARENT
        } else {
            crate::theme_bridge::ThemeBridgeOps::from_gray(LIGHT_MODE_ICON_BG)
        };
        self.direction_button(ui, dir, icon_bg);
        self.swap_button(ui, dir, order, icon_bg);
    }
    fn direction_button(&mut self, ui: &mut egui::Ui, dir: SplitDirection, icon_bg: egui::Color32) {
        let messages = &crate::i18n::I18nOps::get().split_toggle;
        let (dir_icon, dir_tip, next_dir) = if dir == SplitDirection::Horizontal {
            (
                crate::Icon::SplitHorizontal,
                &messages.vertical,
                SplitDirection::Vertical,
            )
        } else {
            (
                crate::Icon::SplitVertical,
                &messages.horizontal,
                SplitDirection::Horizontal,
            )
        };
        let dir_img = dir_icon.ui_image(ui, IconSize::Medium);
        let btn_dir = egui::Button::image(dir_img)
            .min_size(egui::vec2(ICON_BTN_SIZE, ICON_BTN_SIZE))
            .fill(icon_bg);
        let resp_dir = ui.add(btn_dir).on_hover_text(dir_tip);
        resp_dir.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), dir_tip)
        });
        if resp_dir.clicked() {
            self.app.pending_action = AppAction::SetSplitDirection(next_dir);
        }
    }
    fn swap_button(
        &mut self,
        ui: &mut egui::Ui,
        dir: SplitDirection,
        order: PaneOrder,
        icon_bg: egui::Color32,
    ) {
        let i18n = crate::i18n::I18nOps::get();
        let swap_icon = if dir == SplitDirection::Horizontal {
            crate::Icon::SwapHorizontal
        } else {
            crate::Icon::SwapVertical
        };
        let swap_tip = if order == PaneOrder::EditorFirst {
            i18n.split_toggle.preview_first.clone()
        } else {
            i18n.split_toggle.editor_first.clone()
        };
        let swap_img = swap_icon.ui_image(ui, IconSize::Medium);
        let btn_swap = egui::Button::image(swap_img)
            .min_size(egui::vec2(ICON_BTN_SIZE, ICON_BTN_SIZE))
            .fill(icon_bg);
        if ui.add(btn_swap).on_hover_text(swap_tip).clicked() {
            let new_order = match order {
                PaneOrder::EditorFirst => PaneOrder::PreviewFirst,
                PaneOrder::PreviewFirst => PaneOrder::EditorFirst,
            };
            self.app.pending_action = AppAction::SetPaneOrder(new_order);
        }
    }
}
