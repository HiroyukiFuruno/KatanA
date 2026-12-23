#[test]
fn wrap_standalone_a_tag() {
    let src = r#"<a href="foo"><img src="bar"></a>"#;
    let expected = format!("<div>\n{src}\n</div>");
    assert_eq!(HtmlPreviewOps::wrap_standalone_inline_html(src), expected);
}

#[test]
fn wrap_standalone_img_tag() {
    let src = r#"<img src="https://example.com/badge.svg">"#;
    let expected = format!("<div>\n{src}\n</div>");
    assert_eq!(HtmlPreviewOps::wrap_standalone_inline_html(src), expected);
}

#[test]
fn preview_html_keeps_quoted_data_uri_img_as_a_single_image() {
    let src = r#"data:image/svg+xml,%3Csvg xmlns=%22<http://www.w3.org/2000/svg%22> width=%22128%22%3E%3C/svg%3E"#;
    let input = format!(r#"<img src="{src}" width="128" alt="icon">"#);

    assert_eq!(
        HtmlPreviewOps::parse_html(&input, Path::new("/project")),
        format!(r#"<img src="{src}" alt="icon">"#)
    );
}

#[test]
fn do_not_wrap_if_surrounded_by_text() {
    let src = r#"Here is a <a href="foo">link</a> inside text."#;
    assert_eq!(HtmlPreviewOps::wrap_standalone_inline_html(src), src);
}

#[test]
fn wrap_standalone_with_leading_whitespace() {
    let src = "  <a href=\"foo\">link</a>  ";
    let expected = "<div>\n<a href=\"foo\">link</a>\n</div>".to_string();
    assert_eq!(HtmlPreviewOps::wrap_standalone_inline_html(src), expected);
}

#[test]
fn verify_wrapped_html_is_parsed_as_html_block() {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};

    let src = r#"<a href="foo"><img src="bar"></a>"#;
    let processed = HtmlPreviewOps::wrap_standalone_inline_html(src);

    let parser = Parser::new(&processed);
    let mut found_html_block = false;
    for event in parser {
        if let Event::Start(Tag::HtmlBlock) | Event::End(TagEnd::HtmlBlock) | Event::Html(_) = event
        {
            found_html_block = true;
        }
    }

    assert!(
        found_html_block,
        "The wrapped HTML must be recognised as an HtmlBlock by pulldown-cmark so that render_html_fn can handle it"
    );
}
