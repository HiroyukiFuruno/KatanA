use crate::shell::TREE_ROW_HEIGHT;
use crate::shell_ui::TreeRenderContext;
use eframe::egui;

pub(crate) struct DirectoryEntryNode<'a, 'b, 'c> {
    pub path: &'a std::path::Path,
    pub children: &'a [katana_core::workspace::TreeEntry],
    pub ctx: &'a mut TreeRenderContext<'b, 'c>,
}

impl<'a, 'b, 'c> DirectoryEntryNode<'a, 'b, 'c> {
    pub fn new(
        path: &'a std::path::Path,
        children: &'a [katana_core::workspace::TreeEntry],
        ctx: &'a mut TreeRenderContext<'b, 'c>,
    ) -> Self {
        Self {
            path,
            children,
            ctx,
        }
    }

    pub fn show(mut self, ui: &mut egui::Ui) {
        let path = self.path;
        let id = ui.make_persistent_id(format!("dir:{}", path.display()));

        let is_open = self.ctx.expanded_directories.contains(path);

        let mut state =
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, is_open);
        state.set_open(is_open);
        let file_tree_color = ui.visuals().text_color();
        let (rect, mut resp) = ui.allocate_at_least(
            egui::vec2(ui.available_width(), TREE_ROW_HEIGHT),
            egui::Sense::click_and_drag(),
        );
        resp = if ui.ctx().is_being_dragged(resp.id) {
            resp.on_hover_cursor(egui::CursorIcon::Grabbing)
        } else {
            resp.on_hover_cursor(egui::CursorIcon::Grab)
        };

        let target = self.drag(ui, rect, &resp, is_open);
        self.paint(ui, rect, &resp, is_open, file_tree_color, target.as_deref());
        self.interact(ui, resp, state, is_open);
    }
    fn drag(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        resp: &egui::Response,
        is_open: bool,
    ) -> Option<std::path::PathBuf> {
        let path = self.path;
        if resp.drag_started() {
            resp.dnd_set_drag_payload(path.to_path_buf());
        }
        let drag_target_dir = self.drop_target(ui);
        if resp.drag_started() || ui.ctx().is_being_dragged(resp.id) {
            crate::views::panels::explorer::drag::ExplorerDragUi::render_drag_ghost(
                ui,
                path,
                true,
                rect,
                self.ctx.ws_root,
                if is_open {
                    crate::icon::Icon::FolderOpen
                } else {
                    crate::icon::Icon::FolderClosed
                },
            );
        }
        crate::views::panels::explorer::drag::ExplorerDragUi::apply_row_drop(
            resp,
            self.ctx.action,
            true,
            path,
        );

        drag_target_dir
    }

    fn drop_target(&self, ui: &egui::Ui) -> Option<std::path::PathBuf> {
        egui::DragAndDrop::payload::<std::path::PathBuf>(ui.ctx()).and_then(|source_path| {
            crate::views::panels::explorer::drag::ExplorerDragUi::resolve_drop_target_dir(
                source_path.as_path(),
                self.path,
                true,
            )
        })
    }
    fn paint(
        &self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        resp: &egui::Response,
        is_open: bool,
        file_tree_color: egui::Color32,
        drag_target_dir: Option<&std::path::Path>,
    ) {
        let path = self.path;
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
        let accessible_label = format!("dir {}", name);
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &accessible_label)
        });

        if ui.is_rect_visible(rect) {
            crate::views::panels::explorer::dir_entry_paint::DirectoryEntryPaintOps::paint_background_and_drop_hint(
                ui,
                rect,
                resp,
                drag_target_dir,
                self.ctx,
            );
            crate::views::panels::explorer::dir_entry_paint::DirectoryEntryPaintOps::paint_row(
                ui,
                rect,
                self.ctx,
                name,
                is_open,
                file_tree_color,
            );
        }
    }
    fn interact(
        self,
        ui: &mut egui::Ui,
        resp: egui::Response,
        mut state: egui::collapsing_header::CollapsingState,
        is_open: bool,
    ) {
        let path = self.path;
        let children = self.children;
        let ctx = self.ctx;
        if !ctx.disable_context_menu {
            resp.context_menu(|ui| {
                crate::views::panels::tree::TreeContextMenu::new(
                    path,
                    true,
                    Some(children),
                    None,
                    ctx,
                )
                .show(ui);
            });
        }

        if resp.clicked() {
            let new_state = !is_open;
            state.set_open(new_state);
            if new_state {
                ctx.expanded_directories.insert(path.to_path_buf());
            } else {
                ctx.expanded_directories.remove(path);
            }
        }
        state.store(ui.ctx());
    }
}
