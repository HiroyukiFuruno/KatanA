pub mod drag;
pub mod group_header;
mod group_header_palette;
pub mod group_header_popup;
mod group_header_popup_state;
pub(crate) mod group_menu_entry;
pub mod items;
pub mod nav;
pub mod strip_renderer;
pub mod tab_context_menu;
pub mod tab_ghost;
pub mod tab_item;
#[cfg(test)]
mod tab_item_tests;

use crate::app_state::AppAction;
use crate::shell::{TAB_NAV_BUTTONS_AREA_WIDTH, TAB_TOOLTIP_SHOW_DELAY_SECS};
use crate::shell_ui::LIGHT_MODE_ICON_BG;
use crate::views::top_bar::tab_drop_indicator::TabDropIndicator;
use eframe::egui;

const GROUP_HEADER_SCROLL_WIDTH: f32 = 96.0;
const TAB_SCROLL_ESTIMATED_TAB_WIDTH: f32 = 200.0;
const TAB_BAR_ITEM_SPACING: f32 = 8.0;

pub(crate) struct TabBar<'a> {
    pub workspace_root: Option<&'a std::path::Path>,
    pub open_documents: &'a [katana_core::document::Document],
    pub active_doc_idx: Option<usize>,
    pub recently_closed_tabs: &'a std::collections::VecDeque<(std::path::PathBuf, bool)>,
    pub tab_groups: &'a [crate::state::document::TabGroup],
    pub inline_rename_group: &'a Option<String>,
    pub show_dirty_indicator: bool,
    pub scroll_to_active_tab: &'a mut bool,
}

#[derive(Default)]
struct StripState {
    close_idx: Option<usize>,
    tab_action: Option<AppAction>,
    dragged_source: Option<(usize, f32)>,
    tab_rects: Vec<(usize, egui::Rect)>,
}
impl<'a> TabBar<'a> {
    pub fn show(mut self, ui: &mut egui::Ui) -> Option<AppAction> {
        let mut state = StripState::default();
        ui.style_mut().interaction.tooltip_delay = TAB_TOOLTIP_SHOW_DELAY_SECS;
        let icon_bg = self.resolve_icon_bg(ui);

        let available_panel_width = ui.available_width();

        crate::widgets::AlignCenter::new()
            .width(available_panel_width)
            .content(|ui| {
                self.strip_content(ui, available_panel_width, icon_bg, &mut state);
            })
            .show(ui);

        self.resolve_action(state)
    }
    fn resolve_action(&self, state: StripState) -> Option<AppAction> {
        let StripState {
            close_idx,
            mut tab_action,
            dragged_source,
            tab_rects,
        } = state;
        if let Some((src_idx, ghost_x)) = dragged_source {
            let handler = drag::TabDragHandler {
                src_idx,
                ghost_center_x: ghost_x,
                tab_rects: &tab_rects,
                open_documents: self.open_documents,
                tab_groups: self.tab_groups,
            };
            if let Some(a) = handler.resolve() {
                tab_action = Some(a);
            }
        }
        if let Some(idx) = close_idx {
            tab_action = Some(AppAction::CloseDocument(idx));
        }
        tab_action
    }

    fn strip_content(
        &mut self,
        ui: &mut egui::Ui,
        available_panel_width: f32,
        icon_bg: egui::Color32,
        state: &mut StripState,
    ) {
        ui.spacing_mut().item_spacing.x = TAB_BAR_ITEM_SPACING;
        let should_scroll = self.check_scroll_request(ui);
        let scroll_width = available_panel_width - TAB_NAV_BUTTONS_AREA_WIDTH;
        if self.tab_strip_may_overflow(scroll_width) {
            egui::ScrollArea::horizontal()
                .max_width(scroll_width)
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .id_salt("tab_scroll")
                .show(ui, |ui| {
                    self.render_tab_strip(ui, should_scroll, state);
                });
        } else {
            self.render_tab_strip(ui, should_scroll, state);
        }
        if should_scroll {
            ui.memory_mut(|mem| {
                mem.data
                    .remove_temp::<bool>(egui::Id::new("scroll_tab_req"));
            });
            *self.scroll_to_active_tab = false;
        }
        ui.separator();
        nav::TabNavButtons {
            icon_bg,
            doc_count: self.open_documents.len(),
            active_doc_idx: self.active_doc_idx,
            open_documents: self.open_documents,
        }
        .show(ui, &mut state.tab_action);
    }
    fn resolve_icon_bg(&self, ui: &egui::Ui) -> egui::Color32 {
        if ui.visuals().dark_mode {
            crate::theme_bridge::TRANSPARENT
        } else {
            crate::theme_bridge::ThemeBridgeOps::from_gray(LIGHT_MODE_ICON_BG)
        }
    }

    fn check_scroll_request(&self, ui: &mut egui::Ui) -> bool {
        *self.scroll_to_active_tab
            || ui.memory_mut(|mem| {
                mem.data
                    .get_temp::<bool>(egui::Id::new("scroll_tab_req"))
                    .unwrap_or(false)
            })
    }

    fn renderer(&self) -> strip_renderer::DrawItemRenderer<'_> {
        strip_renderer::DrawItemRenderer {
            open_documents: self.open_documents,
            active_doc_idx: self.active_doc_idx,
            workspace_root: self.workspace_root,
            tab_groups: self.tab_groups,
            recently_closed_tabs_empty: self.recently_closed_tabs.is_empty(),
            inline_rename_group: self.inline_rename_group,
            show_dirty_indicator: self.show_dirty_indicator,
        }
    }
    fn draw_items(&self) -> Vec<items::DrawItem<'_>> {
        items::DrawItemCollector {
            open_documents: self.open_documents,
            tab_groups: self.tab_groups,
        }
        .collect()
    }
    fn render_tab_strip(&self, ui: &mut egui::Ui, should_scroll: bool, state: &mut StripState) {
        let StripState {
            tab_action,
            close_idx,
            dragged_source,
            tab_rects,
        } = state;
        let renderer = self.renderer();
        let mut ghost_info_acc = None;
        ui.spacing_mut().item_spacing.x = 0.0;
        for item in self.draw_items() {
            renderer.render(
                ui,
                item,
                should_scroll,
                tab_action,
                close_idx,
                dragged_source,
                tab_rects,
                &mut ghost_info_acc,
            );
        }
        TabDropIndicator {
            tab_rects,
            ghost_info: ghost_info_acc,
            id_salt: "tab_drop_indicator",
        }
        .render(ui);
    }

    fn tab_strip_may_overflow(&self, scroll_width: f32) -> bool {
        let tab_width = self.open_documents.len() as f32 * TAB_SCROLL_ESTIMATED_TAB_WIDTH;
        let group_width = self.tab_groups.len() as f32 * GROUP_HEADER_SCROLL_WIDTH;
        tab_width + group_width > scroll_width
    }
}
