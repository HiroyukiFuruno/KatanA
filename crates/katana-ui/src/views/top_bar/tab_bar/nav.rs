use crate::app_state::AppAction;
use eframe::egui;

pub(crate) struct TabNavButtons<'a> {
    pub icon_bg: egui::Color32,
    pub doc_count: usize,
    pub active_doc_idx: Option<usize>,
    pub open_documents: &'a [katana_core::document::Document],
}

impl<'a> TabNavButtons<'a> {
    pub fn show(self, ui: &mut egui::Ui, tab_action: &mut Option<AppAction>) {
        let nav_enabled = self.doc_count > 1;
        self.render_button(
            ui,
            nav_enabled,
            tab_action,
            crate::Icon::ArrowLeft,
            crate::i18n::I18nOps::get().tab.nav_prev.clone(),
            crate::shell_logic::utils::ShellUtils::prev_tab_index,
        );
        self.render_button(
            ui,
            nav_enabled,
            tab_action,
            crate::Icon::ArrowRight,
            crate::i18n::I18nOps::get().tab.nav_next.clone(),
            crate::shell_logic::utils::ShellUtils::next_tab_index,
        );
    }

    fn render_button(
        &self,
        ui: &mut egui::Ui,
        nav_enabled: bool,
        tab_action: &mut Option<AppAction>,
        icon: crate::Icon,
        label: String,
        index_for: fn(usize, usize) -> usize,
    ) {
        let resp = ui
            .add_enabled(
                nav_enabled,
                egui::Button::image(icon.ui_image(ui, crate::icon::IconSize::Small))
                    .fill(self.icon_bg),
            )
            .on_hover_text(label.clone());
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, nav_enabled, label.clone())
        });

        if resp.clicked()
            && let Some(idx) = self.active_doc_idx
        {
            let new_idx = index_for(idx, self.doc_count);
            *tab_action = Some(AppAction::SelectDocument(
                self.open_documents[new_idx].path.clone(),
            ));
            ui.memory_mut(|m| m.data.insert_temp(egui::Id::new("scroll_tab_req"), true));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TabNavButtons;
    use crate::app_state::AppAction;
    use eframe::egui;

    const TEST_VIEWPORT: egui::Vec2 = egui::vec2(160.0, 80.0);

    fn documents() -> Vec<katana_core::document::Document> {
        ["one.md", "two.md", "three.md"]
            .into_iter()
            .map(katana_core::document::Document::new_empty)
            .collect()
    }

    fn input(events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, TEST_VIEWPORT)),
            events,
            ..egui::RawInput::default()
        }
    }

    fn frame(
        ctx: &egui::Context,
        docs: &[katana_core::document::Document],
        active: Option<usize>,
        events: Vec<egui::Event>,
    ) -> Option<AppAction> {
        let mut action = None;
        let mut output = ctx.run_ui(input(events), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                TabNavButtons {
                    icon_bg: crate::theme_bridge::TRANSPARENT,
                    doc_count: docs.len(),
                    active_doc_idx: active,
                    open_documents: docs,
                }
                .show(ui, &mut action);
            });
        });
        output.textures_delta.clear();
        action
    }

    fn click(rect: egui::Rect, pressed: bool) -> Vec<egui::Event> {
        let pos = rect.center();
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    fn button_rects(ctx: &egui::Context) -> Vec<egui::Rect> {
        let mut rects = ctx.interactive_rects_last_pass();
        rects.sort_by(|a, b| a.left().total_cmp(&b.left()));
        rects
    }

    #[test]
    fn previous_click_wraps_and_requests_scroll() {
        let ctx = egui::Context::default();
        let docs = documents();
        let _ = frame(&ctx, &docs, Some(0), vec![]);
        let rect = button_rects(&ctx)[0];
        let _ = frame(&ctx, &docs, Some(0), click(rect, true));
        let action = frame(&ctx, &docs, Some(0), click(rect, false));
        assert_eq!(
            action,
            Some(AppAction::SelectDocument(docs[2].path.clone()))
        );
        assert!(ctx.data(|data| {
            data.get_temp::<bool>(egui::Id::new("scroll_tab_req"))
                .unwrap_or(false)
        }));
    }

    #[test]
    fn next_click_wraps_to_first_document() {
        let ctx = egui::Context::default();
        let docs = documents();
        let _ = frame(&ctx, &docs, Some(2), vec![]);
        let rect = button_rects(&ctx)[1];
        let _ = frame(&ctx, &docs, Some(2), click(rect, true));
        let action = frame(&ctx, &docs, Some(2), click(rect, false));
        assert_eq!(
            action,
            Some(AppAction::SelectDocument(docs[0].path.clone()))
        );
    }

    #[test]
    fn disabled_or_inactive_navigation_does_not_emit_action() {
        let ctx = egui::Context::default();
        let docs = documents();
        let _ = frame(&ctx, &docs, Some(0), vec![]);
        let previous_rect = button_rects(&ctx)[0];
        let one = vec![katana_core::document::Document::new_empty("one.md")];
        let _ = frame(&ctx, &one, Some(0), vec![]);
        assert!(frame(&ctx, &one, Some(0), click(previous_rect, true)).is_none());
        assert!(frame(&ctx, &one, Some(0), click(previous_rect, false)).is_none());

        let _ = frame(&ctx, &docs, None, vec![]);
        let rect = button_rects(&ctx)[1];
        assert!(frame(&ctx, &docs, None, click(rect, true)).is_none());
        assert!(frame(&ctx, &docs, None, click(rect, false)).is_none());
    }
}
