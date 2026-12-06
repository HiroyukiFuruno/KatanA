use super::types::*;
use crate::shell_ui::TOC_INDENT_PER_LEVEL;
use eframe::egui;

const TOC_ROW_HEIGHT: f32 = 24.0;
const TOC_FONT_SIZE: f32 = 13.0;

struct TocItemRenderResult {
    response: egui::Response,
    nested_scroll: Option<usize>,
}

impl<'a> TocPanel<'a> {
    fn item_text(
        item: &katana_core::markdown::outline::OutlineItem,
        is_active: bool,
    ) -> egui::RichText {
        let mut text = egui::RichText::new(&item.text).size(TOC_FONT_SIZE);
        if is_active || item.level == 1 {
            text = text.strong();
        }
        text
    }

    pub(crate) fn render_toc_item(
        &self,
        ui: &mut egui::Ui,
        ctx: &TocRenderContext<'_>,
        idx: &mut usize,
    ) -> Option<usize> {
        let item = &ctx.items[*idx];
        let is_active = item.index == ctx.active_index;
        let start_idx = *idx;
        let mut end_idx = start_idx + 1;
        while end_idx < ctx.items.len() && ctx.items[end_idx].level > item.level {
            end_idx += 1;
        }
        let has_children = end_idx > start_idx + 1;

        let rendered = if !has_children {
            self.render_leaf_item(ui, item, is_active, idx)
        } else {
            self.render_parent_item(ui, ctx, item, is_active, end_idx, idx)
        };

        Self::scroll_active_item_into_view(
            &rendered.response,
            is_active,
            ctx.auto_scroll_active_item,
        );
        rendered
            .nested_scroll
            .or_else(|| rendered.response.clicked().then_some(item.index))
    }

    fn render_leaf_item(
        &self,
        ui: &mut egui::Ui,
        item: &katana_core::markdown::outline::OutlineItem,
        is_active: bool,
        idx: &mut usize,
    ) -> TocItemRenderResult {
        let id = ui.make_persistent_id(("toc_item", item.index));
        let (_, rect) = ui.allocate_space(egui::vec2(ui.available_width(), TOC_ROW_HEIGHT));
        let response = ui
            .interact(rect, id, egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &item.text));
        if ui.is_rect_visible(rect) {
            self.render_row_background(ui, rect, is_active, &response);
            Self::render_leaf_label(ui, rect, item, is_active, response.hovered());
        }
        *idx += 1;

        TocItemRenderResult {
            response,
            nested_scroll: None,
        }
    }

    fn render_parent_item(
        &self,
        ui: &mut egui::Ui,
        ctx: &TocRenderContext<'_>,
        item: &katana_core::markdown::outline::OutlineItem,
        is_active: bool,
        end_idx: usize,
        idx: &mut usize,
    ) -> TocItemRenderResult {
        let id = ui.make_persistent_id(("toc", item.index));
        let text = Self::item_text(item, is_active);
        let mut inner_scroll = None;
        let accordion_response = crate::widgets::Accordion::new(id, text, |ui| {
            self.render_parent_children(ui, ctx, end_idx, idx, &mut inner_scroll);
        })
        .primary(item.level <= 2)
        .icon_only_toggle(true)
        .default_open(true)
        .active(is_active)
        .force_open(ctx.force_open)
        .show_vertical_line(ctx.show_vertical_lines)
        .indent(TOC_INDENT_PER_LEVEL)
        .show(ui);

        *idx = end_idx;
        TocItemRenderResult {
            response: accordion_response.response,
            nested_scroll: inner_scroll,
        }
    }

    fn render_parent_children(
        &self,
        ui: &mut egui::Ui,
        ctx: &TocRenderContext<'_>,
        end_idx: usize,
        idx: &mut usize,
        inner_scroll: &mut Option<usize>,
    ) {
        *idx += 1;
        while *idx < end_idx {
            if let Some(scroll) = self.render_toc_item(ui, ctx, idx) {
                *inner_scroll = Some(scroll);
            }
        }
    }

    fn render_leaf_label(
        ui: &egui::Ui,
        rect: egui::Rect,
        item: &katana_core::markdown::outline::OutlineItem,
        is_active: bool,
        hovered: bool,
    ) {
        let font_id = egui::TextStyle::Body.resolve(ui.style());
        let text_offset = ui.spacing().icon_width + ui.spacing().item_spacing.x;
        let galley = egui::WidgetText::from(Self::item_text(item, is_active)).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            rect.width() - text_offset,
            font_id,
        );
        let text_pos = egui::pos2(
            rect.min.x + text_offset,
            rect.center().y - galley.size().y / 2.0,
        );
        let text_color = if is_active {
            ui.visuals().selection.stroke.color
        } else if hovered {
            ui.visuals().strong_text_color()
        } else if item.level <= 2 {
            ui.visuals().text_color()
        } else {
            ui.visuals().widgets.inactive.text_color()
        };
        ui.painter().galley(text_pos, galley, text_color);
    }

    fn render_row_background(
        &self,
        ui: &egui::Ui,
        rect: egui::Rect,
        is_active: bool,
        response: &egui::Response,
    ) {
        if is_active || response.hovered() {
            let bg_color = if is_active {
                ui.visuals().selection.bg_fill
            } else {
                ui.visuals().widgets.hovered.bg_fill
            };

            let stroke = if response.hovered() && !is_active {
                ui.visuals().widgets.hovered.bg_stroke
            } else {
                egui::Stroke::NONE
            };

            ui.painter().rect(
                rect,
                ui.style().visuals.widgets.hovered.corner_radius,
                bg_color,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
    }

    pub(crate) fn scroll_active_item_into_view(
        response: &egui::Response,
        is_active: bool,
        should_auto_scroll: bool,
    ) {
        if is_active && should_auto_scroll {
            response.scroll_to_me(None);
        }
    }
}
