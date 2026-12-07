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
