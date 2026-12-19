use super::*;

#[test]
fn text_is_inline() {
    let node = HtmlNode::Text("hello".into());
    assert_eq!(node.display_mode(), DisplayMode::Inline);
    assert!(node.is_inline());
    assert!(!node.is_block());
}

#[test]
fn image_is_inline() {
    let node = HtmlNode::Image {
        src: "icon.png".into(),
        alt: "icon".into(),
    };
    assert_eq!(node.display_mode(), DisplayMode::Inline);
}

#[test]
fn link_is_inline() {
    let node = HtmlNode::Link {
        target: LinkTarget::External("https://example.com".into()),
        children: vec![HtmlNode::Text("click".into())],
    };
    assert_eq!(node.display_mode(), DisplayMode::Inline);
}

#[test]
fn linebreak_is_inline() {
    assert_eq!(HtmlNode::LineBreak.display_mode(), DisplayMode::Inline);
}

#[test]
fn emphasis_is_inline() {
    let node = HtmlNode::Emphasis(vec![HtmlNode::Text("em".into())]);
    assert_eq!(node.display_mode(), DisplayMode::Inline);
}

#[test]
fn strong_is_inline() {
    let node = HtmlNode::Strong(vec![HtmlNode::Text("bold".into())]);
    assert_eq!(node.display_mode(), DisplayMode::Inline);
}

#[test]
fn heading_is_block() {
    let node = HtmlNode::Heading {
        level: 1,
        align: None,
        children: vec![HtmlNode::Text("title".into())],
    };
    assert_eq!(node.display_mode(), DisplayMode::Block);
    assert!(node.is_block());
    assert!(!node.is_inline());
}

#[test]
fn paragraph_is_block() {
    let node = HtmlNode::Paragraph {
        align: None,
        children: vec![HtmlNode::Text("text".into())],
    };
    assert_eq!(node.display_mode(), DisplayMode::Block);
}

#[test]
fn details_is_block() {
    let node = HtmlNode::Details {
        summary: vec![HtmlNode::Text("more".into())],
        children: vec![HtmlNode::Text("body".into())],
    };
    assert_eq!(node.display_mode(), DisplayMode::Block);
}

#[test]
fn table_is_block() {
    let node = HtmlNode::Table {
        headers: vec![vec![HtmlNode::Text("name".into())]],
        rows: vec![vec![vec![HtmlNode::Text("katana".into())]]],
    };
    assert_eq!(node.display_mode(), DisplayMode::Block);
}
