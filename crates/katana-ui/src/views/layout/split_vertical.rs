use crate::shell::KatanaApp;
use crate::shell_ui::{SPLIT_HALF_RATIO, SPLIT_PANEL_MAX_RATIO};
use crate::views::panels::preview::PreviewLogicOps;
use katana_platform::{PaneOrder, SplitDirection};
pub(crate) struct VerticalSplit<'a> {
    pub _ctx: &'a egui::Context,
    pub app: &'a mut KatanaApp,
    pub pane_order: PaneOrder,
}

impl<'a> VerticalSplit<'a> {
    pub fn new(_ctx: &'a egui::Context, app: &'a mut KatanaApp, pane_order: PaneOrder) -> Self {
        Self {
            _ctx,
            app,
            pane_order,
        }
    }

    pub fn show(self, ui: &mut egui::Ui) {
        let app = self.app;
        let pane_order = self.pane_order;
        /* WHY: Use local available height inside the split container, not global window height. */
        let available_height = ui.available_height();
        let half_height = available_height * SPLIT_HALF_RATIO;
        let active_path = app.state.active_document().map(|d| d.path.clone());
        let panel_id = Self::panel_id(pane_order, active_path.as_deref());
        let show_preview_top = pane_order == PaneOrder::PreviewFirst;
        let panel = if show_preview_top {
            egui::Panel::top(panel_id)
        } else {
            egui::Panel::bottom(panel_id)
        };
        let panel = panel
            .resizable(true)
            .default_size(half_height)
            .max_size(available_height * SPLIT_PANEL_MAX_RATIO);
        super::split_content::render(
            ui,
            app,
            panel,
            panel_id,
            active_path,
            SplitDirection::Vertical,
        );
    }
    fn panel_id(pane_order: PaneOrder, active_path: Option<&std::path::Path>) -> egui::Id {
        match pane_order {
            PaneOrder::EditorFirst => {
                PreviewLogicOps::preview_panel_id(active_path, "preview_panel_v_bottom")
            }
            PaneOrder::PreviewFirst => {
                PreviewLogicOps::preview_panel_id(active_path, "preview_panel_v_top")
            }
        }
    }
}
