use super::{HtmlNode, HtmlRenderer, LinkAction, collect_text, egui};
use egui::text::LayoutJob;

impl<'a> HtmlRenderer<'a> {
    pub(in super::super) fn can_use_layout_job(node: &HtmlNode) -> bool {
        match node {
            HtmlNode::Text(_) | HtmlNode::LineBreak => true,
            HtmlNode::Emphasis(children) | HtmlNode::Strong(children) => {
                children.iter().all(Self::can_use_layout_job)
            }
            _ => false,
        }
    }

    pub(in super::super) fn render_text_batch(&mut self, batch: &[&HtmlNode], centered: bool) {
        let mut job = LayoutJob::default();
        job.wrap.max_width = self.ui.available_width();
        job.halign = if centered {
            egui::Align::Center
        } else {
            egui::Align::LEFT
        };

        for node in batch {
            self.append_text_node(&mut job, node);
        }

        let label = egui::Label::new(job).wrap();
        let response = if centered {
            self.ui
                .add_sized(egui::vec2(self.ui.available_width(), 0.0), label)
        } else {
            self.ui.add(label)
        };
        self.trace_text_batch(centered, batch, response.rect);
    }

    fn trace_text_batch(&self, centered: bool, batch: &[&HtmlNode], rect: egui::Rect) {
        self.trace_layout_lazy("text_batch_response", || {
            format!(
                "centered={centered} chars={} response=({:.1},{:.1},{:.1},{:.1})",
                batch
                    .iter()
                    .map(|node| collect_text(std::slice::from_ref(*node)).chars().count())
                    .sum::<usize>(),
                rect.min.x,
                rect.min.y,
                rect.max.x,
                rect.max.y
            )
        });
    }

    pub(in super::super) fn render_centered_children(
        &mut self,
        children: &[HtmlNode],
    ) -> Option<LinkAction> {
        let mut action: Option<LinkAction> = None;
        let mut inline_batch: Vec<&HtmlNode> = Vec::new();
        let mut batch_index: usize = 0;

        for node in children {
            if node.is_block() {
                if let Some(a) = self.flush_centered_inline_batch(&inline_batch, batch_index) {
                    action = Some(a);
                }
                batch_index += 1;
                inline_batch.clear();
                if let Some(a) = self.render_block(node) {
                    action = Some(a);
                }
            } else {
                inline_batch.push(node);
            }
        }

        if let Some(a) = self.flush_centered_inline_batch(&inline_batch, batch_index) {
            action = Some(a);
        }
        action
    }

    pub(in super::super) fn flush_inline_batch(
        &mut self,
        batch: &[&HtmlNode],
    ) -> Option<LinkAction> {
        if batch.is_empty() {
            return None;
        }

        if batch.iter().copied().all(Self::can_use_layout_job) {
            self.render_text_batch(batch, false);
            return None;
        }

        if batch.len() == 1 {
            return self.render_inline(batch[0]);
        }

        let mut action = None;
        self.ui.horizontal_wrapped(|ui| {
            for node in batch {
                let mut inner = HtmlRenderer::new_inner(ui, self.text_color, self.max_image_width);
                inner.is_strong = self.is_strong;
                inner.is_italics = self.is_italics;
                if let Some(a) = inner.render_inline(node) {
                    action = Some(a);
                }
            }
        });
        action
    }
}
