use crate::shell::KatanaApp;
use crate::views::app_frame::types::*;
use eframe::egui;

impl<'a> ExplorerSidebar<'a> {
    /* WHY: Renders the core activity rail items with drag-reorder capabilities. */
    pub(super) fn render_rail_items(ui: &mut egui::Ui, app: &mut KatanaApp) {
        let order = app
            .state
            .config
            .settings
            .settings()
            .layout
            .activity_rail_order
            .clone();

        let mut rail_rects = Vec::new();
        let mut responses = Vec::new();
        Self::render_items(ui, app, &order, &mut rail_rects, &mut responses);
        let mut dragged_source: Option<(usize, f32)> = None;
        let mut current_hovered_drop_y = None;

        ExplorerSidebarDrag::handle_rail_drag_effects(
            ui,
            app,
            responses,
            &rail_rects,
            &mut dragged_source,
            &mut current_hovered_drop_y,
        );

        Self::render_drop_indicator(ui, current_hovered_drop_y);
        Self::apply_drop_action(app, dragged_source, &rail_rects);
    }

    fn render_items<'item>(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        order: &'item [katana_platform::settings::ActivityRailItem],
        rail_rects: &mut Vec<(usize, egui::Rect)>,
        responses: &mut Vec<(
            usize,
            &'item katana_platform::settings::ActivityRailItem,
            egui::Id,
            bool,
            egui::Response,
        )>,
    ) {
        for (idx, item) in order.iter().enumerate() {
            let interact_id = egui::Id::new("rail_drag").with(idx);
            let dragging = ui.ctx().is_being_dragged(interact_id);
            let response = if dragging {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(
                        ui.available_width(),
                        crate::icon::IconSize::Large.to_vec2().y
                            + crate::shell::ACTIVITY_RAIL_PADDING,
                    ),
                    egui::Sense::hover(),
                );
                Some(ui.interact(rect, interact_id, egui::Sense::click_and_drag()))
            } else {
                Self::render_single_act_rail_item(ui, app, item, interact_id, idx)
            };
            if let Some(response) = response {
                rail_rects.push((idx, response.rect));
                responses.push((idx, item, interact_id, dragging, response));
                ui.add_space(crate::shell::ACTIVITY_RAIL_PADDING);
            }
        }
    }

    fn render_drop_indicator(ui: &mut egui::Ui, drop: Option<(f32, egui::Rangef)>) {
        if let Some((target_y, x_range)) = drop {
            let animated_y = ui.ctx().animate_value_with_time(
                egui::Id::new("rail_drop_indicator"),
                target_y,
                crate::shell::TAB_DROP_ANIMATION_TIME,
            );
            ui.painter().hline(
                x_range,
                animated_y,
                egui::Stroke::new(
                    crate::shell::TAB_DROP_INDICATOR_WIDTH,
                    ui.visuals().selection.bg_fill,
                ),
            );
        }
    }

    fn apply_drop_action(
        app: &mut KatanaApp,
        dragged: Option<(usize, f32)>,
        rects: &[(usize, egui::Rect)],
    ) {
        if let Some((src_idx, ghost_y)) = dragged
            && let Some(action) = ExplorerSidebarDrag::resolve_drag_drop_y(src_idx, ghost_y, rects)
        {
            app.pending_action = action;
        }
    }

    /* WHY: Dispatches single item rendering based on activity rail configuration. */
    fn render_single_act_rail_item(
        ui: &mut egui::Ui,
        app: &mut KatanaApp,
        item: &katana_platform::settings::ActivityRailItem,
        interact_id: egui::Id,
        _idx: usize,
    ) -> Option<egui::Response> {
        match item {
            katana_platform::settings::ActivityRailItem::AddWorkspace => {
                ExplorerSidebarItems::render_add_workspace(ui, app, interact_id)
            }
            katana_platform::settings::ActivityRailItem::WorkspaceToggle => {
                ExplorerSidebarItems::render_workspace_toggle(ui, app, interact_id)
            }
            katana_platform::settings::ActivityRailItem::ExplorerToggle => {
                let resp = ExplorerSidebarItems::render_explorer_toggle(ui, app, interact_id);
                /* WHY: Store the button rect so the hover overlay knows where to check containment */
                if let Some(ref r) = resp {
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(egui::Id::new("explorer_btn_rect"), r.rect));
                }
                resp
            }
            katana_platform::settings::ActivityRailItem::Search => {
                ExplorerSidebarItems::render_search_toggle(ui, app, interact_id)
            }
            katana_platform::settings::ActivityRailItem::History => None,
        }
    }
}
