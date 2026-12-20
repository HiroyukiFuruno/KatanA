/* WHY: Refactored HTML inline renderer entry point to maintain a clean structure and manage architectural complexity via specialized sub-modules. */

use eframe::egui;
use katana_core::emoji::EmojiRasterOps;
use katana_core::html::{HtmlNode, LinkAction, LinkTarget};
use unicode_segmentation::UnicodeSegmentation;

use super::types::HtmlRenderer;
use super::{EMOJI_INLINE_DISPLAY_SIZE, EMOJI_INLINE_PIXEL_SIZE, LINE_BREAK_SPACING};

mod link;
mod text;
mod trace;

impl<'a> HtmlRenderer<'a> {
    pub(super) fn render_inline(&mut self, node: &HtmlNode) -> Option<LinkAction> {
        match node {
            HtmlNode::Text(text) => self.render_text_node(text),
            HtmlNode::Image { src, alt: _ } => self.render_image_node(src),
            HtmlNode::Link { target, children } => self.render_link_node(target, children),
            HtmlNode::LineBreak => {
                self.ui.add_space(LINE_BREAK_SPACING);
                None
            }
            HtmlNode::Emphasis(children) => self.render_styled_children(children, true),
            HtmlNode::Strong(children) => self.render_styled_children(children, false),
            _ => None,
        }
    }

    fn render_styled_children(
        &mut self,
        children: &[HtmlNode],
        italics: bool,
    ) -> Option<LinkAction> {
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
        let mut action = None;
        for child in children {
            action = self.render_inline(child).or(action);
        }
        if italics {
            self.is_italics = previous;
        } else {
            self.is_strong = previous;
        }
        action
    }

    fn render_text_node(&mut self, text: &str) -> Option<LinkAction> {
        let mut buffer = String::new();
        let strong = self.is_strong;
        let italics = self.is_italics;
        let color = self.text_color;
        self.ui.scope(|ui| {
            for grapheme in text.graphemes(true) {
                if let Some(bytes) =
                    EmojiRasterOps::render_apple_color_emoji_png(grapheme, EMOJI_INLINE_PIXEL_SIZE)
                {
                    flush_text(ui, &mut buffer, strong, italics, color);
                    ui.add(
                        egui::Image::from_bytes(format!("emoji://{grapheme}"), bytes)
                            .fit_to_exact_size(egui::vec2(
                                EMOJI_INLINE_DISPLAY_SIZE,
                                EMOJI_INLINE_DISPLAY_SIZE,
                            )),
                    );
                } else {
                    buffer.push_str(grapheme);
                }
            }
            flush_text(ui, &mut buffer, strong, italics, color);
        });
        None
    }

    fn render_image_node(&mut self, src: &str) -> Option<LinkAction> {
        let response = self.ui.add(
            egui::Image::new(super::ensure_svg_extension(src))
                .fit_to_original_size(1.0)
                .max_width(self.max_image_width),
        );
        self.trace_layout(
            "image_response",
            format_args!(
                "src={} response=({:.1},{:.1},{:.1},{:.1})",
                trace::BoundedSource::new(src),
                response.rect.min.x,
                response.rect.min.y,
                response.rect.max.x,
                response.rect.max.y
            ),
        );
        None
    }

    fn render_link_node(
        &mut self,
        target: &LinkTarget,
        children: &[HtmlNode],
    ) -> Option<LinkAction> {
        let action = target.default_action();
        let tooltip = target.tooltip_text();
        if children
            .iter()
            .any(|child| matches!(child, HtmlNode::Image { .. }))
        {
            link::HtmlInlineLinkOps::render_link_with_images(self, children, &action, &tooltip)
        } else {
            link::HtmlInlineLinkOps::render_link_text(
                self,
                &super::collect_text(children),
                action,
                &tooltip,
            )
        }
    }
}

fn flush_text(
    ui: &mut egui::Ui,
    buffer: &mut String,
    strong: bool,
    italics: bool,
    color: Option<egui::Color32>,
) {
    if buffer.is_empty() {
        return;
    }
    let mut rich = egui::RichText::new(&*buffer);
    if strong {
        rich = rich.strong();
    }
    if italics {
        rich = rich.italics();
    }
    if let Some(color) = color {
        rich = rich.color(color);
    }
    ui.label(rich);
    buffer.clear();
}
