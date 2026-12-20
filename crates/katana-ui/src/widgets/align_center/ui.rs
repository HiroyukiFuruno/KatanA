use super::types::*;
use eframe::egui;

impl<'a> Default for AlignCenter<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> AlignCenter<'a> {
    const DEFAULT_SPACING: f32 = 8.0;

    pub fn new() -> Self {
        Self {
            left_nodes: Vec::new(),
            right_nodes: Vec::new(),
            spacing: Self::DEFAULT_SPACING,
            interactive: false,
            width: None,
            shrink_to_fit: false,
        }
    }

    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn left(mut self, node: impl FnOnce(&mut egui::Ui) -> egui::Response + 'a) -> Self {
        self.left_nodes.push(Box::new(node));
        self
    }

    pub fn right(mut self, node: impl FnOnce(&mut egui::Ui) -> egui::Response + 'a) -> Self {
        self.right_nodes.push(Box::new(node));
        self
    }

    pub fn content(self, node: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.left(move |ui| {
            node(ui);
            ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())
        })
    }

    pub fn shrink_to_fit(mut self, shrink: bool) -> Self {
        self.shrink_to_fit = shrink;
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let available_width = self.width.unwrap_or_else(|| ui.available_width());
        let row_height = ui.spacing().interact_size.y;

        let sense = if self.interactive {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };

        if self.shrink_to_fit {
            return self.shrink(ui, row_height, sense);
        }
        self.full(ui, available_width, row_height, sense)
    }
    fn shrink(self, ui: &mut egui::Ui, row_height: f32, sense: egui::Sense) -> egui::Response {
        let interactive = self.interactive;
        let final_response = ui.horizontal(|ui| self.nodes(ui)).response;
        let mut rect = final_response.rect;
        if rect.height() < row_height {
            rect = rect.expand2(egui::vec2(0.0, (row_height - rect.height()) / 2.0));
        }

        let response = ui.interact(rect, ui.next_auto_id(), sense);
        Self::paint(ui, interactive, &response, rect);
        response
    }
    fn full(
        self,
        ui: &mut egui::Ui,
        available_width: f32,
        row_height: f32,
        sense: egui::Sense,
    ) -> egui::Response {
        let interactive = self.interactive;
        let final_response = ui
            .allocate_ui_with_layout(
                egui::vec2(available_width, row_height),
                egui::Layout::left_to_right(egui::Align::Center),
                |child_ui| self.nodes(child_ui),
            )
            .response;

        let response = ui.interact(final_response.rect, ui.next_auto_id(), sense);
        Self::paint(ui, interactive, &response, response.rect);
        response
    }
    fn paint(ui: &egui::Ui, interactive: bool, response: &egui::Response, rect: egui::Rect) {
        if interactive && response.hovered() {
            ui.painter().rect_filled(
                rect,
                ui.style().visuals.widgets.hovered.corner_radius,
                ui.style().visuals.widgets.hovered.bg_fill,
            );
        }
    }
    fn nodes(self, child_ui: &mut egui::Ui) {
        child_ui.spacing_mut().item_spacing.x = self.spacing;
        for node_fn in self.left_nodes {
            node_fn(child_ui);
        }
        if self.right_nodes.is_empty() {
            return;
        }
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        let render = |right_ui: &mut egui::Ui| {
            for node_fn in self.right_nodes.into_iter().rev() {
                node_fn(right_ui);
            }
        };
        if self.shrink_to_fit {
            child_ui.with_layout(layout, render);
        } else {
            /* WHY: ポップアップでは左側を描いてから残り幅を測り、右端のボタンの位置を保つ。 */
            let remaining = child_ui.available_width().max(0.0);
            let height = child_ui.available_height();
            child_ui.allocate_ui_with_layout(egui::vec2(remaining, height), layout, render);
        }
    }
}
