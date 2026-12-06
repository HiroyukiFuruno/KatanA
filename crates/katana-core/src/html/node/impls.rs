use std::path::{Path, PathBuf};

use super::types::{DisplayMode, HtmlNode, LinkAction, LinkTarget, TextAlign};

impl LinkTarget {
    pub fn resolve(href: &str, base_dir: &Path) -> Self {
        if href.starts_with("http://")
            || href.starts_with("https://")
            || href.starts_with("Katana://")
        {
            Self::External(href.to_string())
        } else if let Some(anchor) = href.strip_prefix('#') {
            Self::Anchor(anchor.to_string())
        } else {
            Self::InternalFile(base_dir.join(href))
        }
    }

    pub fn default_action(&self) -> LinkAction {
        match self {
            Self::External(url) => LinkAction::OpenInBrowser(url.clone()),
            Self::InternalFile(path) => LinkAction::NavigateCurrentTab(path.clone()),
            Self::Anchor(anchor) => {
                LinkAction::NavigateCurrentTab(PathBuf::from(format!("#{anchor}")))
            }
        }
    }

    pub fn tooltip_text(&self) -> String {
        self.href()
    }

    fn href(&self) -> String {
        match self {
            Self::External(url) => url.clone(),
            Self::InternalFile(path) => path.to_string_lossy().into_owned(),
            Self::Anchor(anchor) => format!("#{anchor}"),
        }
    }
}

impl TextAlign {
    fn html_attribute(self) -> &'static str {
        match self {
            Self::Left => r#" align="left""#,
            Self::Center => r#" align="center""#,
            Self::Right => r#" align="right""#,
        }
    }
}

impl HtmlNode {
    pub fn display_mode(&self) -> DisplayMode {
        match self {
            Self::Heading { .. }
            | Self::Paragraph { .. }
            | Self::Details { .. }
            | Self::Table { .. } => DisplayMode::Block,
            Self::Text(_)
            | Self::Image { .. }
            | Self::Link { .. }
            | Self::LineBreak
            | Self::Emphasis(_)
            | Self::Strong(_) => DisplayMode::Inline,
        }
    }

    pub fn is_inline(&self) -> bool {
        self.display_mode() == DisplayMode::Inline
    }

    pub fn is_block(&self) -> bool {
        self.display_mode() == DisplayMode::Block
    }

    pub fn render_to_html(nodes: &[HtmlNode]) -> String {
        let mut html = String::new();
        for node in nodes {
            match node {
                Self::Text(text) => html.push_str(text),
                Self::LineBreak => html.push_str("<br>"),
                Self::Image { src, alt } => {
                    html.push_str(&format!(r#"<img src="{src}" alt="{alt}">"#));
                }
                Self::Link { target, children } => {
                    let href = target.href();
                    html.push_str(&format!(r#"<a href="{href}">"#));
                    html.push_str(&Self::render_to_html(children));
                    html.push_str("</a>");
                }
                Self::Heading {
                    level,
                    align,
                    children,
                } => {
                    let align_attr = align.map(TextAlign::html_attribute).unwrap_or("");
                    html.push_str(&format!("<h{level}{align_attr}>"));
                    html.push_str(&Self::render_to_html(children));
                    html.push_str(&format!("</h{level}>"));
                }
                Self::Paragraph { align, children } => {
                    let align_attr = align.map(TextAlign::html_attribute).unwrap_or("");
                    html.push_str(&format!("<p{align_attr}>"));
                    html.push_str(&Self::render_to_html(children));
                    html.push_str("</p>");
                }
                Self::Details { summary, children } => {
                    html.push_str("<details><summary>");
                    html.push_str(&Self::render_to_html(summary));
                    html.push_str("</summary>");
                    html.push_str(&Self::render_to_html(children));
                    html.push_str("</details>");
                }
                Self::Table { headers, rows } => {
                    Self::render_table_html(headers, rows, &mut html);
                }
                Self::Emphasis(children) => {
                    html.push_str("<em>");
                    html.push_str(&Self::render_to_html(children));
                    html.push_str("</em>");
                }
                Self::Strong(children) => {
                    html.push_str("<strong>");
                    html.push_str(&Self::render_to_html(children));
                    html.push_str("</strong>");
                }
            }
        }
        html
    }

    fn render_table_html(headers: &[Vec<Self>], rows: &[Vec<Vec<Self>>], html: &mut String) {
        html.push_str("<table>");
        Self::render_table_headers_html(headers, html);
        html.push_str("<tbody>");
        Self::render_table_rows_html(rows, html);
        html.push_str("</tbody></table>");
    }

    fn render_table_headers_html(headers: &[Vec<Self>], html: &mut String) {
        if headers.is_empty() {
            return;
        }
        html.push_str("<thead><tr>");
        for header in headers {
            html.push_str("<th>");
            html.push_str(&Self::render_to_html(header));
            html.push_str("</th>");
        }
        html.push_str("</tr></thead>");
    }

    fn render_table_rows_html(rows: &[Vec<Vec<Self>>], html: &mut String) {
        for row in rows {
            html.push_str("<tr>");
            for cell in row {
                html.push_str("<td>");
                html.push_str(&Self::render_to_html(cell));
                html.push_str("</td>");
            }
            html.push_str("</tr>");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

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
}
