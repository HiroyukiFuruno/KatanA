/* WHY: Encapsulated link rendering logic to manage UI complexity and maintain strict line limits. */

use super::super::EMOJI_INLINE_PIXEL_SIZE;
use super::super::types::HtmlRenderer;
use super::text::HtmlInlineTextOps;
use super::trace::BoundedSource;
use eframe::egui;
use katana_core::emoji::EmojiRasterOps;
use katana_core::html::{HtmlNode, LinkAction};
use unicode_segmentation::UnicodeSegmentation;

#[cfg(test)]
mod tests;

pub struct HtmlInlineLinkOps;

impl HtmlInlineLinkOps {
    pub(crate) fn render_link_with_images<'a>(
        renderer: &mut HtmlRenderer<'a>,
        children: &[HtmlNode],
        action: &LinkAction,
        tooltip: &str,
    ) -> Option<LinkAction> {
        let mut clicked = false;
        for child in children {
            if let HtmlNode::Image { src, alt: _ } = child {
                clicked |= Self::render_linked_image(renderer, src, tooltip);
            } else if let HtmlNode::Text(t) = child {
                Self::render_text_node_in_link(renderer, t, tooltip, &mut clicked);
            }
        }
        if clicked { Some(action.clone()) } else { None }
    }

    fn render_linked_image(renderer: &mut HtmlRenderer<'_>, src: &str, tooltip: &str) -> bool {
        let response = renderer
            .ui
            .add(
                egui::Image::new(super::super::ensure_svg_extension(src))
                    .fit_to_original_size(1.0)
                    .max_width(renderer.max_image_width)
                    .sense(egui::Sense::click()),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(tooltip);
        renderer.trace_layout(
            "linked_image_response",
            format_args!(
                "src={} response=({:.1},{:.1},{:.1},{:.1})",
                BoundedSource::new(src),
                response.rect.min.x,
                response.rect.min.y,
                response.rect.max.x,
                response.rect.max.y
            ),
        );
        response.clicked()
    }

    fn render_text_node_in_link(
        renderer: &mut HtmlRenderer<'_>,
        t: &str,
        tooltip: &str,
        clicked: &mut bool,
    ) {
        let is_strong = renderer.is_strong;
        let is_italics = renderer.is_italics;
        let mut text_buffer = String::new();
        renderer.ui.scope(|ui| {
            Self::render_graphemes(
                ui,
                t,
                tooltip,
                &mut text_buffer,
                clicked,
                is_strong,
                is_italics,
            )
        });
    }

    fn render_graphemes(
        ui: &mut egui::Ui,
        text: &str,
        tooltip: &str,
        buffer: &mut String,
        clicked: &mut bool,
        strong: bool,
        italics: bool,
    ) {
        ui.spacing_mut().item_spacing.x = 0.0;
        for grapheme in text.graphemes(true) {
            let Some(bytes) =
                EmojiRasterOps::render_apple_color_emoji_png(grapheme, EMOJI_INLINE_PIXEL_SIZE)
            else {
                buffer.push_str(grapheme);
                continue;
            };
            flush_link_text(ui, buffer, clicked, tooltip, strong, italics);
            HtmlInlineTextOps::render_emoji_with_underline(ui, grapheme, bytes, tooltip, clicked);
        }
        flush_link_text(ui, buffer, clicked, tooltip, strong, italics);
    }

    pub(crate) fn render_link_text<'a>(
        renderer: &mut HtmlRenderer<'a>,
        text: &str,
        action: LinkAction,
        tooltip: &str,
    ) -> Option<LinkAction> {
        let mut clicked = false;
        Self::render_text_node_in_link(renderer, text, tooltip, &mut clicked);

        if clicked { Some(action) } else { None }
    }
}

fn flush_link_text(
    ui: &mut egui::Ui,
    buffer: &mut String,
    clicked: &mut bool,
    tooltip: &str,
    strong: bool,
    italics: bool,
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
    let response = ui
        .add(
            egui::Label::new(rich.color(ui.visuals().hyperlink_color).underline())
                .sense(egui::Sense::click()),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    *clicked |= response.clicked();
    buffer.clear();
}
