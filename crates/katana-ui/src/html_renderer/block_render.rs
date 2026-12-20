use eframe::egui;
use katana_core::html::{HtmlNode, LinkAction, TextAlign};

use super::types::HtmlRenderer;
use super::{
    HEADING_H2_SIZE, HEADING_H3_SIZE, HEADING_LEVEL_1, HEADING_LEVEL_2, HEADING_LEVEL_3,
    collect_text,
};

fn build_heading_rt(text: &str, level: u8) -> egui::RichText {
    if level == HEADING_LEVEL_1 {
        egui::RichText::new(text).heading()
    } else if level == HEADING_LEVEL_2 {
        egui::RichText::new(text).strong().size(HEADING_H2_SIZE)
    } else if level == HEADING_LEVEL_3 {
        egui::RichText::new(text).strong().size(HEADING_H3_SIZE)
    } else {
        egui::RichText::new(text).strong()
    }
}

impl<'a> HtmlRenderer<'a> {
    pub(super) fn render_block(&mut self, node: &HtmlNode) -> Option<LinkAction> {
        match node {
            HtmlNode::Paragraph { align, children } => match align {
                Some(TextAlign::Center) => self.render_centered_children(children),
                _ => self.render_nodes(children),
            },
            HtmlNode::Heading {
                level,
                align,
                children,
            } => self.render_heading(*level, *align, children),
            HtmlNode::Details { summary, children } => self.render_details(summary, children),
            HtmlNode::Table { headers, rows } => self.render_table(headers, rows),
            _ => None,
        }
    }

    fn render_heading(
        &mut self,
        level: u8,
        align: Option<TextAlign>,
        children: &[HtmlNode],
    ) -> Option<LinkAction> {
        let mut rich = build_heading_rt(&collect_text(children), level);
        if let Some(color) = self.text_color {
            rich = rich.color(color);
        }
        if align == Some(TextAlign::Center) {
            let width = self.ui.available_width();
            let response = self.ui.allocate_ui_with_layout(
                egui::vec2(width, 0.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    ui.set_width(width);
                    ui.label(rich);
                },
            );
            self.trace_layout(
                "centered_heading_response",
                format_args!(
                    "level={} response=({:.1},{:.1},{:.1},{:.1})",
                    level,
                    response.response.rect.min.x,
                    response.response.rect.min.y,
                    response.response.rect.max.x,
                    response.response.rect.max.y
                ),
            );
        } else {
            self.ui.label(rich);
        }
        None
    }

    fn render_details(
        &mut self,
        summary: &[HtmlNode],
        children: &[HtmlNode],
    ) -> Option<LinkAction> {
        let text = collect_text(summary);
        let title = if text.trim().is_empty() {
            "Details".to_string()
        } else {
            text
        };
        let mut action = None;
        let (color, width) = (self.text_color, self.max_image_width);
        egui::CollapsingHeader::new(title)
            .default_open(true)
            .show(self.ui, |ui| {
                action = HtmlRenderer::new_inner(ui, color, width).render_nodes(children);
            });
        action
    }
}

mod text_batch;
