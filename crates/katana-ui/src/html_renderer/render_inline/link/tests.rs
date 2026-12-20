use super::super::super::HtmlRenderer;
use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use katana_core::html::{HtmlNode, LinkAction, LinkTarget};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

const TEST_VIEWPORT_WIDTH: f32 = 600.0;
const TEST_VIEWPORT_HEIGHT: f32 = 200.0;

fn render_and_click(nodes: Vec<HtmlNode>, label: Option<&str>) -> Option<LinkAction> {
    let observed = Rc::new(RefCell::new(None));
    let observed_in_ui = Rc::clone(&observed);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT))
        .build_ui(move |ui| {
            if let Some(action) = HtmlRenderer::new(ui, Path::new(".")).render(&nodes) {
                *observed_in_ui.borrow_mut() = Some(action);
            }
        });

    harness.step();
    if let Some(label) = label {
        harness.get_by_label_contains(label).click();
    } else {
        harness.get_by_role(egui::accesskit::Role::Image).click();
    }
    harness.run();
    let result = observed.borrow().clone();
    result
}

#[test]
fn plain_text_link_click_returns_external_action() {
    let target = "https://example.test/plain";
    let action = render_and_click(
        vec![HtmlNode::Link {
            target: LinkTarget::External(target.to_owned()),
            children: vec![HtmlNode::Text("Plain".to_owned())],
        }],
        Some("Plain"),
    );

    assert_eq!(action, Some(LinkAction::OpenInBrowser(target.to_owned())));
}

#[test]
fn emoji_containing_link_click_returns_external_action() {
    let target = "https://example.test/emoji";
    let action = render_and_click(
        vec![HtmlNode::Link {
            target: LinkTarget::External(target.to_owned()),
            children: vec![HtmlNode::Text("Emoji\u{1f600}".to_owned())],
        }],
        Some("Emoji"),
    );

    assert_eq!(action, Some(LinkAction::OpenInBrowser(target.to_owned())));
}

#[test]
fn image_containing_link_click_returns_external_action() {
    let target = "https://example.test/image";
    let action = render_and_click(
        vec![HtmlNode::Link {
            target: LinkTarget::External(target.to_owned()),
            children: vec![
                HtmlNode::Image {
                    src: "https://example.test/image.png".to_owned(),
                    alt: "linked image".to_owned(),
                },
                HtmlNode::Text("Image".to_owned()),
            ],
        }],
        None,
    );

    assert_eq!(action, Some(LinkAction::OpenInBrowser(target.to_owned())));
}

fn styled_children(target: &str) -> Vec<HtmlNode> {
    vec![
        HtmlNode::Link {
            target: LinkTarget::External(target.to_owned()),
            children: vec![HtmlNode::Text("Styled".to_owned())],
        },
        HtmlNode::LineBreak,
        HtmlNode::Text("Following content".to_owned()),
    ]
}

fn assert_styled_link_height(style: fn(Vec<HtmlNode>) -> HtmlNode) {
    let target = "https://example.test/styled";
    let node = style(styled_children(target));
    let frames = Rc::new(RefCell::new(Vec::new()));
    let rendered = Rc::clone(&frames);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT))
        .build_ui(move |ui| {
            let layout = ui.scope(|ui| HtmlRenderer::new(ui, Path::new(".")).render_inline(&node));
            rendered
                .borrow_mut()
                .push((layout.inner, layout.response.rect.height()));
        });
    harness.step();
    let height = frames.borrow().last().expect("initial layout").1;
    harness.get_by_label_contains("Styled").click();
    harness.run();
    let expected = Some(LinkAction::OpenInBrowser(target.to_owned()));
    let frames = frames.borrow();
    let click = frames
        .iter()
        .find(|frame| frame.0 == expected)
        .expect("link click");
    assert_eq!(click.1, height);
}

#[test]
fn styled_link_keeps_following_content_on_click() {
    assert_styled_link_height(HtmlNode::Strong);
    assert_styled_link_height(HtmlNode::Emphasis);
}
