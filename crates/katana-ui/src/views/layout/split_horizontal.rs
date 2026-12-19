use crate::shell::KatanaApp;
use crate::shell::SPLIT_PREVIEW_PANEL_MIN_WIDTH;
use crate::shell_ui::SPLIT_HALF_RATIO;
use crate::views::panels::preview::PreviewLogicOps;
use katana_platform::{PaneOrder, SplitDirection};

pub(crate) struct HorizontalSplit<'a> {
    pub _ctx: &'a egui::Context,
    pub app: &'a mut KatanaApp,
    pub pane_order: PaneOrder,
}
impl<'a> HorizontalSplit<'a> {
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
        /* WHY: Use local available width inside the split container, not global window width. */
        let available_width = ui.available_width();
        let half_width = (available_width * SPLIT_HALF_RATIO).max(SPLIT_PREVIEW_PANEL_MIN_WIDTH);
        let active_path = app.state.active_document().map(|d| d.path.clone());
        let panel_id = Self::panel_id(pane_order, active_path.as_deref());
        let panel_side = match pane_order {
            PaneOrder::EditorFirst => egui::Panel::right(panel_id),
            PaneOrder::PreviewFirst => egui::Panel::left(panel_id),
        };
        let panel = panel_side
            .resizable(true)
            .min_size(SPLIT_PREVIEW_PANEL_MIN_WIDTH)
            .max_size(available_width * crate::shell_ui::SPLIT_PANEL_MAX_RATIO)
            .default_size(half_width);
        super::split_content::render(
            ui,
            app,
            panel,
            panel_id,
            active_path,
            SplitDirection::Horizontal,
        );
    }
    fn panel_id(pane_order: PaneOrder, active_path: Option<&std::path::Path>) -> egui::Id {
        match pane_order {
            PaneOrder::EditorFirst => {
                PreviewLogicOps::preview_panel_id(active_path, "preview_panel_h_right")
            }
            PaneOrder::PreviewFirst => {
                PreviewLogicOps::preview_panel_id(active_path, "preview_panel_h_left")
            }
        }
    }
}
