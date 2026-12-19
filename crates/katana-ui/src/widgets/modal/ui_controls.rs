use super::*;

/* WHY: Tuning constants for title-bar layout measurement. */
const TITLE_ICON_PX: f32 = 12.0;
const TITLE_BTN_PADDING: f32 = 8.0;
const TITLE_SIDE_MIN: f32 = 56.0;
const TITLE_SIDE_EXTRA: f32 = 8.0;

impl<'a> Modal<'a> {
    pub(super) fn render_title_bar<T>(
        ui: &mut egui::Ui,
        title: &str,
        controls: ModalWindowControls,
        on_window_button: &mut impl FnMut(ModalWindowButton) -> Option<T>,
    ) -> Option<T> {
        let mut result = None;

        let count = if controls.show_fullscreen { 2.0 } else { 1.0 };
        let side_width =
            (count * (TITLE_ICON_PX + TITLE_BTN_PADDING)).max(TITLE_SIDE_MIN) + TITLE_SIDE_EXTRA;
        let available_width = ui.available_width();
        let row_height = ui.spacing().interact_size.y;
        let center_width = (available_width - side_width * 2.0).max(0.0);

        ui.allocate_ui_with_layout(
            egui::vec2(available_width, row_height),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                let side = egui::vec2(side_width, row_height);
                let mac = cfg!(target_os = "macos");
                result = Self::title_side(ui, side, true, mac, controls, on_window_button);
                Self::title_center(ui, title, egui::vec2(center_width, row_height));

                let right = Self::title_side(ui, side, false, !mac, controls, on_window_button);
                result = right.or(result.take());
            },
        );

        result
    }

    fn title_center(ui: &mut egui::Ui, title: &str, size: egui::Vec2) {
        ui.allocate_ui_with_layout(
            size,
            egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
            |center_ui| {
                center_ui.label(egui::RichText::new(title).strong());
            },
        );
    }

    fn title_side<T>(
        ui: &mut egui::Ui,
        size: egui::Vec2,
        left: bool,
        active: bool,
        controls: ModalWindowControls,
        on_window_button: &mut impl FnMut(ModalWindowButton) -> Option<T>,
    ) -> Option<T> {
        let layout = if left {
            egui::Layout::left_to_right(egui::Align::Center)
        } else {
            egui::Layout::right_to_left(egui::Align::Center)
        };
        ui.allocate_ui_with_layout(size, layout, |ui| {
            if active {
                Self::render_window_controls(ui, controls, on_window_button)
            } else {
                None
            }
        })
        .inner
    }
    pub(super) fn render_window_controls<T>(
        ui: &mut egui::Ui,
        controls: ModalWindowControls,
        on_window_button: &mut impl FnMut(ModalWindowButton) -> Option<T>,
    ) -> Option<T> {
        let fullscreen_label = if controls.is_fullscreen {
            controls.exit_fullscreen_tooltip
        } else {
            controls.enter_fullscreen_tooltip
        };
        let mut result = None;

        let controls_layout = if cfg!(target_os = "macos") {
            egui::Layout::left_to_right(egui::Align::Center)
        } else {
            egui::Layout::right_to_left(egui::Align::Center)
        };

        ui.with_layout(controls_layout, |ui| {
            if Self::control_clicked(ui, crate::Icon::Close, controls.close_tooltip) {
                result = on_window_button(ModalWindowButton::Close);
            }
            if controls.show_fullscreen
                && Self::control_clicked(ui, crate::Icon::Fullscreen, fullscreen_label)
            {
                result = on_window_button(ModalWindowButton::Fullscreen);
            }
        });

        result
    }

    fn control_clicked(ui: &mut egui::Ui, icon: crate::Icon, tooltip: &str) -> bool {
        ui.add(icon.button(ui, crate::icon::IconSize::Small).frame(false))
            .on_hover_text(tooltip)
            .clicked()
    }
}
