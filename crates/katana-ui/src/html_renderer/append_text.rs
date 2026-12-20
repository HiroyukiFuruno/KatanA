use eframe::egui;
use eframe::egui::text::LayoutJob;
use katana_core::html::{HtmlNode, LinkAction};

use super::collect_text;
use super::types::HtmlRenderer;

const CENTERED_ITEM_SPACING: f32 = 4.0;

impl<'a> HtmlRenderer<'a> {
    pub(super) fn append_text_node(&mut self, job: &mut LayoutJob, node: &HtmlNode) {
        match node {
            HtmlNode::Text(text) => self.append_rich_text(job, text, false),
            HtmlNode::Emphasis(children) => self.append_styled_children(job, children, true),
            HtmlNode::Strong(children) => self.append_styled_children(job, children, false),
            HtmlNode::Link { children, .. } => self.append_link_text(job, children),
            HtmlNode::LineBreak => self.append_rich_text(job, "\n", false),
            _ => {}
        }
    }

    fn append_rich_text(&self, job: &mut LayoutJob, text: &str, link: bool) {
        let mut rich = egui::RichText::new(text);
        if link {
            rich = rich.underline().color(self.ui.visuals().hyperlink_color);
        }
        if self.is_strong {
            rich = rich.strong();
        }
        if self.is_italics {
            rich = rich.italics();
        }
        if !link && let Some(color) = self.text_color {
            rich = rich.color(color);
        }
        rich.append_to(
            job,
            self.ui.style().as_ref(),
            egui::FontSelection::Default,
            egui::Align::Center,
        );
    }

    fn append_styled_children(
        &mut self,
        job: &mut LayoutJob,
        children: &[HtmlNode],
        italics: bool,
    ) {
        let previous = if italics {
            self.is_italics
        } else {
            self.is_strong
        };
        if italics {
            self.is_italics = true;
        } else {
            self.is_strong = true;
        }
        for child in children {
            self.append_text_node(job, child);
        }
        if italics {
            self.is_italics = previous;
        } else {
            self.is_strong = previous;
        }
    }

    fn append_link_text(&mut self, job: &mut LayoutJob, children: &[HtmlNode]) {
        let text = children
            .iter()
            .filter_map(|node| match node {
                HtmlNode::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect::<String>();
        if !text.is_empty() {
            self.append_rich_text(job, &text, true);
        } else {
            for child in children {
                self.append_text_node(job, child);
            }
        }
    }

    pub(super) fn flush_centered_inline_batch(
        &mut self,
        batch: &[&HtmlNode],
        batch_index: usize,
    ) -> Option<LinkAction> {
        if batch.is_empty() {
            return None;
        }

        if batch.iter().copied().all(Self::can_use_layout_job) {
            self.render_text_batch(batch, true);
            return None;
        }

        if batch.len() == 1 {
            let mut action = None;
            let response = self.ui.vertical_centered(|ui| {
                let mut inner = HtmlRenderer::new_inner(ui, self.text_color, self.max_image_width);
                action = inner.render_inline(batch[0]);
            });
            self.trace_layout(
                "centered_single_response",
                format_args!(
                    "response=({:.1},{:.1},{:.1},{:.1})",
                    response.response.rect.min.x,
                    response.response.rect.min.y,
                    response.response.rect.max.x,
                    response.response.rect.max.y,
                ),
            );
            return action;
        }

        self.flush_centered_multi_batch(batch, batch_index)
    }

    fn centered_batch_id(&self, batch: &[&HtmlNode], batch_index: usize) -> egui::Id {
        use std::hash::Hasher;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        hasher.write_usize(batch_index);
        hasher.write_usize(batch.len());
        let text_content = batch
            .iter()
            .map(|node| collect_text(std::slice::from_ref(*node)))
            .collect::<String>();
        hasher.write(text_content.as_bytes());
        self.ui.id().with("centered_batch").with(hasher.finish())
    }

    fn centered_child(&mut self, bounds: egui::Rect, content_size: egui::Vec2) -> egui::Ui {
        let centered_rect = egui::Align2::CENTER_TOP.align_size_within_rect(content_size, bounds);
        let builder = egui::UiBuilder::new()
            .max_rect(egui::Rect::from_min_size(
                centered_rect.min,
                egui::vec2(bounds.width(), bounds.height()),
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(false));
        let mut child_ui = self.ui.new_child(builder);
        child_ui.spacing_mut().item_spacing.x = CENTERED_ITEM_SPACING;
        child_ui
    }

    fn flush_centered_multi_batch(
        &mut self,
        batch: &[&HtmlNode],
        batch_index: usize,
    ) -> Option<LinkAction> {
        let id = self.centered_batch_id(batch, batch_index);
        let bounds = self.ui.available_rect_before_wrap();
        let mut memorized = true;
        let content_size = self.ui.ctx().data(|r| r.get_temp(id)).unwrap_or_else(|| {
            memorized = false;
            bounds.size()
        });
        let mut child_ui = self.centered_child(bounds, content_size);
        let mut action = None;
        for node in batch {
            let mut inner =
                HtmlRenderer::new_inner(&mut child_ui, self.text_color, self.max_image_width);
            action = inner.render_inline(node).or(action);
        }
        let new_size = child_ui.min_size();
        if new_size != content_size || !memorized {
            self.ui.ctx().data_mut(|w| w.insert_temp(id, new_size));
        }
        let (_, response) = self
            .ui
            .allocate_space(egui::vec2(bounds.width(), new_size.y));
        self.trace_centered_multi(batch_index, memorized, content_size, &child_ui, response);
        action
    }

    fn trace_centered_multi(
        &self,
        index: usize,
        memorized: bool,
        content: egui::Vec2,
        child: &egui::Ui,
        response: egui::Rect,
    ) {
        self.trace_layout("centered_multi_response", format_args!("batch_index={index} memorized={memorized} content=({:.1},{:.1}) child_min=({:.1},{:.1},{:.1},{:.1}) response=({:.1},{:.1},{:.1},{:.1})", content.x, content.y, child.min_rect().min.x, child.min_rect().min.y, child.min_rect().max.x, child.min_rect().max.y, response.min.x, response.min.y, response.max.x, response.max.y));
    }
}
