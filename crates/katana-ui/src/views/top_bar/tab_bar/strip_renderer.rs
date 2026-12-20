use crate::app_state::AppAction;
use eframe::egui;

use super::group_header;
use super::items;
use super::tab_item;

pub(super) struct DrawItemRenderer<'a> {
    pub open_documents: &'a [katana_core::document::Document],
    pub active_doc_idx: Option<usize>,
    pub workspace_root: Option<&'a std::path::Path>,
    pub tab_groups: &'a [crate::state::document::TabGroup],
    pub recently_closed_tabs_empty: bool,
    pub inline_rename_group: &'a Option<String>,
    pub show_dirty_indicator: bool,
}

impl<'a> DrawItemRenderer<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &self,
        ui: &mut egui::Ui,
        item: items::DrawItem<'_>,
        should_scroll: bool,
        tab_action: &mut Option<AppAction>,
        close_idx: &mut Option<usize>,
        dragged_source: &mut Option<(usize, f32)>,
        tab_rects: &mut Vec<(usize, egui::Rect)>,
        ghost_info_acc: &mut Option<(egui::Rect, egui::Rangef)>,
    ) {
        match item {
            items::DrawItem::GroupHeader(g) => self.render_group_header(ui, g, tab_action),
            items::DrawItem::Tab { idx, group } => {
                let res = self.render_tab(ui, idx, group, should_scroll, tab_action);
                if let Some(res) = res {
                    Self::record_tab_result(
                        idx,
                        res,
                        close_idx,
                        dragged_source,
                        tab_rects,
                        ghost_info_acc,
                    );
                }
            }
        }
    }

    fn render_tab(
        &self,
        ui: &mut egui::Ui,
        idx: usize,
        group: Option<&crate::state::document::TabGroup>,
        should_scroll: bool,
        tab_action: &mut Option<AppAction>,
    ) -> Option<tab_item::TabItemResult> {
        tab_item::TabItem {
            idx,
            doc: &self.open_documents[idx],
            is_active: self.active_doc_idx == Some(idx),
            group,
            ws_root: self.workspace_root,
            tab_groups: self.tab_groups,
            recently_closed_tabs_empty: self.recently_closed_tabs_empty,
            should_scroll,
            show_dirty_indicator: self.show_dirty_indicator,
            row_top: ui.cursor().min.y,
        }
        .show(ui, tab_action)
    }

    fn render_group_header(
        &self,
        ui: &mut egui::Ui,
        group: &crate::state::document::TabGroup,
        tab_action: &mut Option<AppAction>,
    ) {
        group_header::GroupHeader {
            g: group,
            groups: self.tab_groups,
            inline_rename_group: self.inline_rename_group.as_ref(),
        }
        .show(ui, tab_action);
    }

    fn record_tab_result(
        idx: usize,
        result: tab_item::TabItemResult,
        close_idx: &mut Option<usize>,
        dragged_source: &mut Option<(usize, f32)>,
        tab_rects: &mut Vec<(usize, egui::Rect)>,
        ghost_info_acc: &mut Option<(egui::Rect, egui::Rangef)>,
    ) {
        tab_rects.push((idx, result.rect));
        if let Some(close) = result.close_idx {
            *close_idx = Some(close);
        }
        if let Some(ghost) = result.ghost_info {
            *ghost_info_acc = Some(ghost);
        }
        if let Some(source) = result.dragged_source {
            *dragged_source = Some(source);
        }
    }
}
