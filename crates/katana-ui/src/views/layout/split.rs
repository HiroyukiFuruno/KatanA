use katana_platform::SplitDirection;

use crate::app::preview::PreviewOps;
use crate::shell::KatanaApp;
use crate::theme_bridge;
use crate::views::panels::preview::PreviewContent;
use katana_platform::PaneOrder;
#[cfg(test)]
#[path = "split_background_regression_tests.rs"]
mod background_regression_tests;
pub(crate) struct SplitMode<'a> {
    pub _ctx: &'a egui::Context,
    pub app: &'a mut KatanaApp,
    pub split_dir: SplitDirection,
    pub pane_order: PaneOrder,
}
impl<'a> SplitMode<'a> {
    pub fn new(
        _ctx: &'a egui::Context,
        app: &'a mut KatanaApp,
        split_dir: SplitDirection,
        pane_order: PaneOrder,
    ) -> Self {
        Self {
            _ctx,
            app,
            split_dir,
            pane_order,
        }
    }
    pub fn show(self, ui: &mut egui::Ui) {
        let app = self.app;
        let split_dir = self.split_dir;
        let pane_order = self.pane_order;
        let ctx = ui.ctx().clone();
        let is_markdown = app
            .state
            .active_document()
            .is_some_and(|document| is_markdown_path(&document.path));
        paint_split_background(ui, is_markdown);
        match split_dir {
            SplitDirection::Horizontal => HorizontalSplit::new(&ctx, app, pane_order).show(ui),
            SplitDirection::Vertical => VerticalSplit::new(&ctx, app, pane_order).show(ui),
        };
    }
}

fn is_markdown_path(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
        })
}

fn paint_split_background(ui: &egui::Ui, is_markdown: bool) {
    if is_markdown {
        ui.painter().rect_filled(
            ui.available_rect_before_wrap(),
            0.0,
            ui.visuals().window_fill(),
        );
    }
}

pub(crate) use super::split_horizontal::HorizontalSplit;

pub(crate) use super::split_vertical::VerticalSplit;

pub(crate) struct PreviewOnly<'a> {
    pub ui: &'a mut egui::Ui,
    pub app: &'a mut KatanaApp,
}
impl<'a> PreviewOnly<'a> {
    pub fn new(ui: &'a mut egui::Ui, app: &'a mut KatanaApp) -> Self {
        Self { ui, app }
    }
    pub fn show(self) {
        let ui = self.ui;
        let app = self.app;
        Self::paint_preview(ui, app);
        let active_path = app.state.active_document().map(|d| d.path.clone());
        if let Some(path) = active_path {
            Self::show_document(ui, app, path);
        } else {
            ui.centered_and_justified(|ui| {
                ui.label(
                    crate::i18n::I18nOps::get()
                        .workspace
                        .no_document_selected
                        .clone(),
                );
            });
        }
    }
    fn show_document(ui: &mut egui::Ui, app: &mut KatanaApp, path: std::path::PathBuf) {
        let pane = crate::shell::KatanaApp::get_preview_pane(&mut app.tab_previews, path);
        PreviewContent::new(
            pane,
            app.state.document.active_document(),
            &mut app.state.scroll,
            &mut app.pending_action,
            false,
            Some(app.state.search.doc_search.query.clone()),
            Some(app.state.search.doc_search_active_index),
        )
        .show(ui);

        /* WHY: In PreviewOnly mode, there is no editor to consume the scroll_to_line request. */
        /* WHY: We consume it here right after PreviewContent has processed it. */
        app.state.scroll.scroll_to_line = None;
    }
    fn paint_preview(ui: &egui::Ui, app: &KatanaApp) {
        ui.painter().rect_filled(
            ui.max_rect(),
            0.0,
            theme_bridge::ThemeBridgeOps::rgb_to_color32(
                app.state
                    .config
                    .settings
                    .settings()
                    .effective_theme_colors()
                    .preview
                    .background,
            ),
        );
    }
}

#[cfg(test)]
mod tests;
