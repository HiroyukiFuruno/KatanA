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
            Self::render_node_html(node, &mut html);
        }
        html
    }

    fn render_node_html(node: &Self, html: &mut String) {
        match node {
            Self::Text(text) => html.push_str(text),
            Self::LineBreak => html.push_str("<br>"),
            Self::Image { src, alt } => html.push_str(&format!(r#"<img src="{src}" alt="{alt}">"#)),
            Self::Link { .. }
            | Self::Heading { .. }
            | Self::Paragraph { .. }
            | Self::Details { .. } => Self::render_container_html(node, html),
            Self::Table { headers, rows } => Self::render_table_html(headers, rows, html),
            Self::Emphasis(children) => Self::append_wrapped_html(html, "<em>", children, "</em>"),
            Self::Strong(children) => {
                Self::append_wrapped_html(html, "<strong>", children, "</strong>")
            }
        }
    }

    fn render_container_html(node: &Self, html: &mut String) {
        match node {
            Self::Link { target, children } => {
                let opening = format!(r#"<a href="{}">"#, target.href());
                Self::append_wrapped_html(html, &opening, children, "</a>");
            }
            Self::Heading {
                level,
                align,
                children,
            } => {
                let opening = format!(
                    "<h{}{}>",
                    level,
                    align.map(TextAlign::html_attribute).unwrap_or("")
                );
                Self::append_wrapped_html(html, &opening, children, &format!("</h{level}>"));
            }
            Self::Paragraph { align, children } => {
                let opening = format!("<p{}>", align.map(TextAlign::html_attribute).unwrap_or(""));
                Self::append_wrapped_html(html, &opening, children, "</p>");
            }
            Self::Details { summary, children } => {
                Self::render_details_html(summary, children, html);
            }
            _ => unreachable!("container renderer called for inline node"),
        }
    }

    fn render_details_html(summary: &[Self], children: &[Self], html: &mut String) {
        html.push_str("<details><summary>");
        html.push_str(&Self::render_to_html(summary));
        html.push_str("</summary>");
        html.push_str(&Self::render_to_html(children));
        html.push_str("</details>");
    }

    fn append_wrapped_html(html: &mut String, opening: &str, children: &[HtmlNode], closing: &str) {
        html.push_str(opening);
        html.push_str(&Self::render_to_html(children));
        html.push_str(closing);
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
            Self::append_wrapped_html(html, "<th>", header, "</th>");
        }
        html.push_str("</tr></thead>");
    }

    fn render_table_rows_html(rows: &[Vec<Vec<Self>>], html: &mut String) {
        for row in rows {
            html.push_str("<tr>");
            for cell in row {
                Self::append_wrapped_html(html, "<td>", cell, "</td>");
            }
            html.push_str("</tr>");
        }
    }
}

#[cfg(test)]
mod classification_tests;
#[cfg(test)]
mod render_tests;
