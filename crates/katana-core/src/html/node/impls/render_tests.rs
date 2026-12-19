use super::*;
use std::path::Path;

#[test]
fn aligned_headings_and_paragraphs_use_the_same_attribute() {
    for (align, attribute) in [
        (None, ""),
        (Some(TextAlign::Left), " align=\"left\""),
        (Some(TextAlign::Center), " align=\"center\""),
        (Some(TextAlign::Right), " align=\"right\""),
    ] {
        let nodes = vec![
            HtmlNode::Heading {
                level: 2,
                align,
                children: vec![HtmlNode::Text("title".into())],
            },
            HtmlNode::Paragraph {
                align,
                children: vec![HtmlNode::Text("body".into())],
            },
        ];
        assert_eq!(
            HtmlNode::render_to_html(&nodes),
            format!("<h2{attribute}>title</h2><p{attribute}>body</p>")
        );
    }
}

#[test]
fn links_render_external_internal_and_anchor_targets() {
    for (target, expected) in [
        (
            LinkTarget::External("https://example.com".into()),
            "https://example.com",
        ),
        (
            LinkTarget::InternalFile(PathBuf::from("document.md")),
            "document.md",
        ),
        (LinkTarget::Anchor("section".into()), "#section"),
    ] {
        let nodes = [HtmlNode::Link {
            target,
            children: vec![HtmlNode::Text("link".into())],
        }];
        assert_eq!(
            HtmlNode::render_to_html(&nodes),
            format!("<a href=\"{expected}\">link</a>")
        );
    }
}

#[test]
fn render_details_to_html() {
    let nodes = vec![HtmlNode::Details {
        summary: vec![HtmlNode::Text("more".into())],
        children: vec![HtmlNode::Paragraph {
            align: None,
            children: vec![HtmlNode::Text("body".into())],
        }],
    }];

    assert_eq!(
        HtmlNode::render_to_html(&nodes),
        "<details><summary>more</summary><p>body</p></details>"
    );
}

#[test]
fn render_table_to_html() {
    let nodes = vec![HtmlNode::Table {
        headers: vec![vec![HtmlNode::Text("Name".into())]],
        rows: vec![vec![vec![HtmlNode::Text("KatanA".into())]]],
    }];

    assert_eq!(
        HtmlNode::render_to_html(&nodes),
        "<table><thead><tr><th>Name</th></tr></thead><tbody><tr><td>KatanA</td></tr></tbody></table>"
    );
}

#[test]
fn tooltip_text_external() {
    let target = LinkTarget::External("https://example.com".into());
    assert_eq!(target.tooltip_text(), "https://example.com");
}

#[test]
fn tooltip_text_internal() {
    let target = LinkTarget::InternalFile(PathBuf::from("/path/to/file.md"));
    assert_eq!(target.tooltip_text(), "/path/to/file.md");
}

#[test]
fn tooltip_text_anchor() {
    let target = LinkTarget::Anchor("section-2".into());
    assert_eq!(target.tooltip_text(), "#section-2");
}

#[test]
fn resolve_external_https() {
    let target = LinkTarget::resolve("https://github.com/org/repo", Path::new("/project"));
    assert_eq!(
        target,
        LinkTarget::External("https://github.com/org/repo".into())
    );
    assert_eq!(
        target.default_action(),
        LinkAction::OpenInBrowser("https://github.com/org/repo".into())
    );
}

#[test]
fn resolve_external_http() {
    let target = LinkTarget::resolve("http://example.com", Path::new("/project"));
    assert_eq!(target, LinkTarget::External("http://example.com".into()));
    assert_eq!(
        target.default_action(),
        LinkAction::OpenInBrowser("http://example.com".into())
    );
}

#[test]
fn resolve_internal_file() {
    let target = LinkTarget::resolve("README.ja.md", Path::new("/project"));
    assert_eq!(
        target,
        LinkTarget::InternalFile(PathBuf::from("/project/README.ja.md"))
    );
    assert_eq!(
        target.default_action(),
        LinkAction::NavigateCurrentTab(PathBuf::from("/project/README.ja.md"))
    );
}

#[test]
fn resolve_anchor() {
    let target = LinkTarget::resolve("#installation", Path::new("/project"));
    assert_eq!(target, LinkTarget::Anchor("installation".into()));
    assert_eq!(
        target.default_action(),
        LinkAction::NavigateCurrentTab(PathBuf::from("#installation"))
    );
}
