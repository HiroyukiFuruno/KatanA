#[test]
fn readme_html_patterns_parsed_as_html_blocks_for_render_html_fn() {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

    let source = r#"<p align="center">
  <img src="assets/icon.iconset/icon_128x128.png" width="128" alt="KatanA Desktop">
</p>

<h1 align="center">KatanA Desktop</h1>

<p align="center">
  A fast, lightweight Markdown workspace for macOS — built with Rust and egui.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT"></a>
  <a href="https://github.com/repo/actions"><img src="https://github.com/repo/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
</p>

<p align="center">
  English | <a href="README.ja.md">\u{65e5}\u{672c}\u{8a9e}</a>
</p>

---

## What is KatanA

Some text here.
"#;

    let processed = HtmlPreviewOps::wrap_standalone_inline_html(source);

    let parser = Parser::new_ext(&processed, Options::all());
    let mut html_blocks: Vec<String> = Vec::new();
    let mut in_html_block = false;
    let mut current_html = String::new();

    for event in parser {
        match event {
            Event::Start(Tag::HtmlBlock) => {
                in_html_block = true;
                current_html.clear();
            }
            Event::Html(text) if in_html_block => {
                current_html.push_str(&text);
            }
            Event::End(TagEnd::HtmlBlock) => {
                html_blocks.push(current_html.clone());
                in_html_block = false;
            }
            Event::InlineHtml(text) => {
                panic!(
                    "HTML should NOT be parsed as InlineHtml (would bypass render_html_fn): {:?}",
                    text.as_ref()
                );
            }
            _ => {}
        }
    }

    assert!(
        html_blocks.len() >= 5,
        "Expected at least 5 HTML blocks from README header, got {}: {:?}",
        html_blocks.len(),
        html_blocks
    );

    let badge_block = html_blocks
        .iter()
        .find(|b| b.contains("img.shields.io"))
        .expect("Badge HTML block must exist");
    assert!(
        badge_block.contains(r#"<p align="center">"#),
        "Badge block must start with <p align=\"center\">, got: {badge_block}"
    );
    assert!(
        badge_block.contains("</p>"),
        "Badge block must contain closing </p>, got: {badge_block}"
    );
    assert!(
        badge_block.contains(r#"<a href="LICENSE">"#),
        "Badge block must contain license link, got: {badge_block}"
    );

    let icon_block = html_blocks
        .iter()
        .find(|b| b.contains("icon_128x128"))
        .expect("Icon HTML block must exist");
    assert!(
        icon_block.contains(r#"<p align="center">"#),
        "Icon block must be inside centered paragraph"
    );

    let heading_block = html_blocks
        .iter()
        .find(|b| b.contains("<h1"))
        .expect("Heading HTML block must exist");
    assert!(
        heading_block.contains("KatanA Desktop"),
        "Heading must contain title text, got: {heading_block}"
    );
}
