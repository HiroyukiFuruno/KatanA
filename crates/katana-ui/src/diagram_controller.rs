use crate::i18n;
use crate::icon::{Icon, IconSize};
use crate::preview_pane::ViewerState;
use crate::theme_bridge::ThemeBridgeOps;
use eframe::egui::{self, Shape, Vec2};

mod layout;

const BUTTON_SIZE: f32 = 28.0;
const MARGIN: f32 = 8.0;
const GAP: f32 = 2.0;
const GRID_DIM: f32 = 3.0;
const CORNER_RADIUS: u8 = 6;
const CONTROL_ICON_ALPHA: u8 = 0xf0;
const CONTROL_ICON_HOVER_ALPHA: u8 = 0xff;
const CONTROL_BG_ALPHA: u8 = 0x95;
const CONTROL_BG_HOVER_ALPHA: u8 = 0xbb;
const CONTROL_BG_ACTIVE_ALPHA: u8 = 0xe0;
const CONTROL_STROKE_ALPHA: u8 = 0x55;
const CONTROL_STROKE_HOVER_ALPHA: u8 = 0x9a;
const CONTROL_STROKE_FOCUS_ALPHA: u8 = 0xe0;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ControlAction {
    None,
}

type ControlButton = (Icon, &'static str, Option<fn(&mut ViewerState)>);
const GRID_COLUMNS: usize = 3;
pub(crate) struct DiagramControllerOps;

impl DiagramControllerOps {
    fn control_icon_color(is_hovered: bool, is_active: bool) -> egui::Color32 {
        if is_active || is_hovered {
            ThemeBridgeOps::from_white_alpha(CONTROL_ICON_HOVER_ALPHA)
        } else {
            ThemeBridgeOps::from_white_alpha(CONTROL_ICON_ALPHA)
        }
    }

    fn control_background_color(is_hovered: bool, is_active: bool) -> egui::Color32 {
        if is_active {
            ThemeBridgeOps::from_black_alpha(CONTROL_BG_ACTIVE_ALPHA)
        } else if is_hovered {
            ThemeBridgeOps::from_black_alpha(CONTROL_BG_HOVER_ALPHA)
        } else {
            ThemeBridgeOps::from_black_alpha(CONTROL_BG_ALPHA)
        }
    }

    fn control_stroke(is_hovered: bool, is_active: bool, has_focus: bool) -> egui::Stroke {
        if has_focus {
            egui::Stroke::new(
                1.0,
                ThemeBridgeOps::from_white_alpha(CONTROL_STROKE_FOCUS_ALPHA),
            )
        } else if is_active || is_hovered {
            egui::Stroke::new(
                1.0,
                ThemeBridgeOps::from_white_alpha(CONTROL_STROKE_HOVER_ALPHA),
            )
        } else {
            egui::Stroke::new(1.0, ThemeBridgeOps::from_white_alpha(CONTROL_STROKE_ALPHA))
        }
    }

    fn render_control_button(
        ui: &mut egui::Ui,
        rect: egui::Rect,
        icon: Icon,
        tooltip: &str,
        clickable: bool,
    ) -> egui::Response {
        let (is_hovered, is_active) = ui.input(|i| {
            let hovered = i.pointer.hover_pos().is_some_and(|pos| rect.contains(pos));
            let active = i.pointer.primary_down() && hovered;
            (hovered, active)
        });
        let is_active = clickable && is_active;
        let response = Self::place_control_button(ui, rect, icon, tooltip, is_hovered, is_active);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tooltip)
        });

        let has_focus = response.has_focus();
        if has_focus {
            ui.painter().add(Shape::rect_stroke(
                rect,
                egui::CornerRadius::same(CORNER_RADIUS),
                Self::control_stroke(is_hovered, is_active, true),
                egui::StrokeKind::Inside,
            ));
        }

        response.on_hover_text(tooltip)
    }

    fn place_control_button(
        ui: &mut egui::Ui,
        rect: egui::Rect,
        icon: Icon,
        tooltip: &str,
        is_hovered: bool,
        is_active: bool,
    ) -> egui::Response {
        /* WHY: 手動配置したボタンで親のカーソルを戻すと、画像下の操作領域や後続内容が重なる。 */
        ui.place(
            rect,
            egui::Button::image(
                icon.image(IconSize::Large)
                    .tint(Self::control_icon_color(is_hovered, is_active))
                    .alt_text(tooltip),
            )
            .fill(Self::control_background_color(is_hovered, is_active))
            .stroke(Self::control_stroke(is_hovered, is_active, false)),
        )
    }

    fn button_rect(container: egui::Rect, column: f32, row: f32) -> egui::Rect {
        let size = BUTTON_SIZE * GRID_DIM + GAP * (GRID_DIM - 1.0);
        let origin = container.right_bottom() - Vec2::splat(size + MARGIN);
        let offset = Vec2::new(column, row) * (BUTTON_SIZE + GAP);
        egui::Rect::from_min_size(origin + offset, Vec2::splat(BUTTON_SIZE))
    }

    const BUTTON_COUNT: usize = GRID_COLUMNS * GRID_COLUMNS - 1;
    fn buttons() -> [ControlButton; Self::BUTTON_COUNT] {
        let dc = &i18n::I18nOps::get().preview.diagram_controller;
        [
            (Icon::PanUp, &dc.pan_up, Some(ViewerState::pan_up)),
            (Icon::ZoomIn, &dc.zoom_in, Some(ViewerState::zoom_in)),
            (Icon::PanLeft, &dc.pan_left, Some(ViewerState::pan_left)),
            (Icon::ResetView, &dc.reset, Some(ViewerState::reset)),
            (Icon::PanRight, &dc.pan_right, Some(ViewerState::pan_right)),
            (Icon::Info, &dc.trackpad_help, None),
            (Icon::PanDown, &dc.pan_down, Some(ViewerState::pan_down)),
            (Icon::ZoomOut, &dc.zoom_out, Some(ViewerState::zoom_out)),
        ]
    }
    pub(crate) fn draw_controls(
        ui: &mut egui::Ui,
        state: &mut ViewerState,
        container_rect: egui::Rect,
    ) -> ControlAction {
        /* WHY: 左上は画像を覆わないよう空けておく。 */
        for (index, (icon, tooltip, action)) in Self::buttons().into_iter().enumerate() {
            let slot = index + 1;
            let rect = Self::button_rect(
                container_rect,
                (slot % GRID_COLUMNS) as f32,
                (slot / GRID_COLUMNS) as f32,
            );
            let response = Self::render_control_button(ui, rect, icon, tooltip, action.is_some());
            if response.clicked()
                && let Some(run) = action
            {
                run(state);
            }
        }
        ControlAction::None
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod interaction_tests;
