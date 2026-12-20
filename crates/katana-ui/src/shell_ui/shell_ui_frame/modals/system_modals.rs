/* WHY: Isolated system-level modals (About, Settings, Meta, Updates, Slideshow) for clear responsibility. */

use crate::app_state::AppAction;
use crate::shell::KatanaApp;
use eframe::egui;

impl KatanaApp {
    pub(crate) fn show_system_modals(&mut self, ctx: &egui::Context) {
        self.show_slideshow_dialog(ctx);
        self.show_settings_dialog(ctx);
        self.show_about_dialog(ctx);
        self.show_metadata_dialog(ctx);
        self.show_update_dialog(ctx);
        self.show_fullscreen_preview_dialog(ctx);
    }

    fn show_slideshow_dialog(&mut self, ctx: &egui::Context) {
        if self.state.layout.show_slideshow
            && !crate::views::panels::preview::PreviewMenuAvailability::for_app(
                self,
                crate::views::panels::preview::PreviewMenu::Slideshow,
            )
        {
            self.state.layout.show_slideshow = false;
            if !self.state.layout.was_os_fullscreen_before_slideshow {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            }
        }
        if self.state.layout.show_slideshow {
            if let Some(doc) = self.state.active_document() {
                if let Some(preview) = self.tab_previews.iter_mut().find(|p| p.path == doc.path) {
                    crate::preview_pane::FullscreenLogicOps::render_slideshow_modal(
                        ctx,
                        &mut self.state.layout,
                        &mut preview.pane,
                    );
                } else {
                    self.state.layout.show_slideshow = false;
                }
            } else {
                self.state.layout.show_slideshow = false;
            }
        }
    }

    fn show_settings_dialog(&mut self, ctx: &egui::Context) {
        if let Some(settings_action) = crate::settings::SettingsWindow::new(
            &mut self.state,
            &mut self.presentation.settings_preview,
        )
        .show(ctx)
        .filter(|_| matches!(self.pending_action, AppAction::None))
        {
            self.pending_action = settings_action;
        }
    }

    fn show_about_dialog(&mut self, ctx: &egui::Context) {
        if self.presentation.show_about {
            crate::views::modals::about::AboutModal::new(
                &mut self.presentation.show_about,
                self.about_icon.as_ref(),
                &mut self.pending_action,
            )
            .show(ctx);
            if matches!(self.pending_action, AppAction::ShowReleaseNotes) {
                self.presentation.show_about = false;
            }
        }
    }

    fn show_metadata_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = self.presentation.show_meta_info_for.clone() {
            let mut is_open = true;
            let actual_doc = self
                .state
                .document
                .open_documents
                .iter()
                .find(|d| d.path == path);
            crate::views::modals::meta_info::MetaInfoModal::new(&mut is_open, &path, actual_doc)
                .show(ctx);
            if !is_open {
                self.presentation.show_meta_info_for = None;
            }
        }
    }

    fn show_update_dialog(&mut self, ctx: &egui::Context) {
        if self.show_update_dialog {
            crate::views::modals::update::UpdateModal::new(
                &mut self.show_update_dialog,
                &self.state,
                &mut self.presentation.update_markdown_cache,
                &mut self.pending_action,
            )
            .show(ctx);
        }
    }

    fn show_fullscreen_preview_dialog(&mut self, ctx: &egui::Context) {
        if !self.state.layout.show_slideshow
            && let Some(active_path) = self.state.active_document().map(|doc| doc.path.clone())
            && let Some(preview) = self
                .tab_previews
                .iter_mut()
                .find(|preview| preview.path == active_path)
        {
            preview.pane.render_fullscreen_modal(ctx);
        }
    }
}
