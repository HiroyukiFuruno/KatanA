use super::{HtmlBrowserSurface, frame_position, frame_scroll_delta};
use eframe::egui::{self, Vec2};
use katana_document_viewer::browser_session::HtmlBrowserInput;

impl HtmlBrowserSurface {
    pub(super) fn forward_input(
        &mut self,
        ui: &egui::Ui,
        rect: egui::Rect,
        response: &egui::Response,
    ) {
        if self.frame.is_none() {
            return;
        }

        let pointer_position = ui.input(|input| input.pointer.hover_pos());
        self.forward_focus(ui, response);
        self.forward_pointer_move(rect, response, pointer_position);
        self.forward_pointer_down(rect, ui, response, pointer_position);
        self.forward_pointer_up(rect, ui, response, pointer_position);
        self.forward_scroll(ui, rect, response);
        self.forward_keyboard_events(ui);
    }

    fn forward_pointer_move(
        &mut self,
        rect: egui::Rect,
        response: &egui::Response,
        pointer_position: Option<egui::Pos2>,
    ) {
        let Some(position) = pointer_position else {
            return;
        };
        if !response.hovered() || self.last_pointer_position == Some(position) {
            return;
        }

        let Some(viewport) = self.frame.as_ref().map(|frame| frame.viewport) else {
            return;
        };
        self.last_pointer_position = Some(position);
        let position = frame_position(rect, position, viewport);
        self.dispatch(HtmlBrowserInput::PointerMove {
            x: position.x,
            y: position.y,
        });
    }

    fn forward_pointer_down(
        &mut self,
        rect: egui::Rect,
        ui: &egui::Ui,
        response: &egui::Response,
        pointer_position: Option<egui::Pos2>,
    ) {
        let Some(position) = pointer_position else {
            return;
        };
        if !response.hovered() || !ui.input(|input| input.pointer.primary_pressed()) {
            return;
        }

        let Some(viewport) = self.frame.as_ref().map(|frame| frame.viewport) else {
            return;
        };
        let position = frame_position(rect, position, viewport);
        self.primary_pointer_pressed = true;
        self.dispatch(HtmlBrowserInput::PointerDown {
            x: position.x,
            y: position.y,
            button: 0,
        });
    }

    fn forward_pointer_up(
        &mut self,
        rect: egui::Rect,
        ui: &egui::Ui,
        response: &egui::Response,
        pointer_position: Option<egui::Pos2>,
    ) {
        if !ui.input(|input| input.pointer.primary_released()) {
            return;
        }

        let Some(viewport) = self.frame.as_ref().map(|frame| frame.viewport) else {
            return;
        };
        let Some(input) = self.take_pointer_release(rect, pointer_position, viewport) else {
            return;
        };
        self.dispatch(input);
        if response.hovered() {
            self.apply_focus_change(Some(true));
        }
    }

    fn take_pointer_release(
        &mut self,
        rect: egui::Rect,
        pointer_position: Option<egui::Pos2>,
        viewport: katana_document_viewer::browser_session::HtmlBrowserViewport,
    ) -> Option<HtmlBrowserInput> {
        if !self.primary_pointer_pressed {
            return None;
        }
        self.primary_pointer_pressed = false;
        let position = pointer_position
            .or(self.last_pointer_position)
            .map(|position| frame_position(rect, position, viewport))
            .unwrap_or(egui::pos2(-1.0, -1.0));
        Some(HtmlBrowserInput::PointerUp {
            x: position.x,
            y: position.y,
            button: 0,
        })
    }

    fn forward_focus(&mut self, ui: &egui::Ui, response: &egui::Response) {
        let primary_pressed = ui.input(|input| input.pointer.primary_pressed());
        let focus = (self.focused && primary_pressed && !response.hovered()).then_some(false);
        self.apply_focus_change(focus);
    }

    fn apply_focus_change(&mut self, focus: Option<bool>) {
        let Some(focused) = focus else {
            return;
        };
        self.focused = focused;
        self.dispatch(HtmlBrowserInput::Focus { focused });
    }

    fn forward_scroll(&mut self, ui: &egui::Ui, rect: egui::Rect, response: &egui::Response) {
        if !response.hovered() {
            return;
        }

        let delta = ui.input_mut(|input| {
            let delta = input.smooth_scroll_delta;
            /* WHY: HTML側で滑らかなスクロール残量を消費し、外側のeguiが二重適用しないようにするため。 */
            input.smooth_scroll_delta = Vec2::ZERO;
            delta
        });
        if delta == Vec2::ZERO {
            return;
        }

        let Some(viewport) = self.frame.as_ref().map(|frame| frame.viewport) else {
            return;
        };
        let delta = browser_scroll_delta(rect, delta, viewport);
        self.dispatch(HtmlBrowserInput::Scroll {
            delta_x: delta.x,
            delta_y: delta.y,
        });
    }

    pub(super) fn dispatch(&mut self, input: HtmlBrowserInput) {
        let Some(adapter) = &self.adapter else {
            return;
        };
        match adapter.dispatch_input(input) {
            Ok(()) => self.await_frame(),
            Err(error) => self.record_adapter_error("input", None, error),
        }
    }
}

fn browser_scroll_delta(
    rect: egui::Rect,
    ui_delta: Vec2,
    viewport: katana_document_viewer::browser_session::HtmlBrowserViewport,
) -> Vec2 {
    frame_scroll_delta(rect, -ui_delta, viewport)
}

#[cfg(test)]
#[path = "image_html_surface_input_tests.rs"]
mod tests;
