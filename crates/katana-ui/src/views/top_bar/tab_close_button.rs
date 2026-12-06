use eframe::egui;

pub(crate) struct TabCloseButton;

impl TabCloseButton {
    pub(crate) fn render(
        ui: &mut egui::Ui,
        close_rect: egui::Rect,
        id: egui::Id,
        icon: crate::Icon,
        label: String,
        visible: bool,
    ) -> egui::Response {
        if visible {
            let icon_rect = egui::Rect::from_center_size(
                close_rect.center(),
                crate::icon::IconSize::Small.to_vec2(),
            );
            ui.put(icon_rect, icon.ui_image(ui, crate::icon::IconSize::Small));
        }
        let sense = if visible {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let response = ui
            .interact(close_rect, id, sense)
            .on_hover_text(label.clone());
        if visible {
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label.clone())
            });
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::TabCloseButton;
    use eframe::egui;

    const TEST_OFFSET: f32 = 8.0;
    const TEST_BUTTON_SIZE: f32 = 24.0;
    const TEST_SCREEN_SIZE: f32 = 64.0;

    fn test_rect() -> egui::Rect {
        egui::Rect::from_min_size(
            egui::pos2(TEST_OFFSET, TEST_OFFSET),
            egui::vec2(TEST_BUTTON_SIZE, TEST_BUTTON_SIZE),
        )
    }

    fn raw_input(events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(TEST_SCREEN_SIZE, TEST_SCREEN_SIZE),
            )),
            events,
            ..egui::RawInput::default()
        }
    }

    fn frame(ctx: &egui::Context, visible: bool, events: Vec<egui::Event>) -> bool {
        let mut clicked = false;
        let mut output = ctx.run_ui(raw_input(events), |ui| {
            clicked = TabCloseButton::render(
                ui,
                test_rect(),
                egui::Id::new("tab_close_button_test"),
                crate::Icon::Close,
                "Close".to_owned(),
                visible,
            )
            .clicked();
        });
        output.textures_delta.clear();
        clicked
    }

    fn click_input(pressed: bool) -> Vec<egui::Event> {
        let pos = test_rect().center();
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

    #[test]
    fn visible_button_is_clickable_and_registers_accessibility_path() {
        let ctx = egui::Context::default();
        let _ = frame(&ctx, true, vec![]);
        let _ = frame(&ctx, true, click_input(true));
        assert!(frame(&ctx, true, click_input(false)));
    }

    #[test]
    fn hidden_button_only_tracks_hover_and_does_not_click() {
        let ctx = egui::Context::default();
        let _ = frame(&ctx, false, vec![]);
        let _ = frame(&ctx, false, click_input(true));
        assert!(!frame(&ctx, false, click_input(false)));
    }
}
