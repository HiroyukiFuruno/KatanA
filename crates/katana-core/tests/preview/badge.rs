#[test]
fn standalone_sponsor_badge_parsed_as_html_block_after_wrapping() {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

    let source = r#"Some text here.

<a href="https://github.com/sponsors/HiroyukiFuruno"><img src="https://img.shields.io/badge/Sponsor.svg" alt="Sponsor"></a>

More text.
"#;

    let processed = HtmlPreviewOps::wrap_standalone_inline_html(source);

    let parser = Parser::new_ext(&processed, Options::all());
    let mut html_blocks: Vec<String> = Vec::new();
    let mut in_html_block = false;
    let mut current_html = String::new();
    let mut found_inline_html = false;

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
            Event::InlineHtml(_) => {
                found_inline_html = true;
            }
            _ => {}
        }
    }

    assert!(
        !found_inline_html,
        "Standalone <a><img></a> must NOT be parsed as InlineHtml after wrapping"
    );
    assert!(
        !html_blocks.is_empty(),
        "Standalone sponsor badge must be parsed as an HTML block"
    );
    let sponsor_block = html_blocks
        .iter()
        .find(|b| b.contains("Sponsor"))
        .expect("Sponsor HTML block must exist");
    assert!(
        sponsor_block.contains("<a href="),
        "Sponsor block must contain the link tag"
    );
}

#[test]
fn do_not_wrap_tags_inside_p_block() {
    let src = concat!(
        "<p align=\"center\">\n",
        "  <a href=\"LICENSE\"><img src=\"badge1.svg\" alt=\"License: MIT\"></a>\n",
        "  <a href=\"https://example.com/ci\"><img src=\"badge2.svg\" alt=\"CI\"></a>\n",
        "  <img src=\"badge3.svg\" alt=\"Platform\">\n",
        "</p>\n"
    );
    assert_eq!(
        HtmlPreviewOps::wrap_standalone_inline_html(src),
        src,
        "Tags inside <p> blocks must not be wrapped with <div>"
    );
}

#[test]
fn do_not_wrap_tags_inside_heading_block() {
    let src = "<h1 align=\"center\">Title</h1>\n";
    assert_eq!(
        HtmlPreviewOps::wrap_standalone_inline_html(src),
        src,
        "Content inside <h1> must not be modified"
    );
}
