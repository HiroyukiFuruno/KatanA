const BADGE_PREFIX_LEN: usize = "[![".len();

#[derive(Debug, Clone, PartialEq, Eq)]
struct MdImage {
    src: String,
    alt: String,
    consumed: usize,
}

fn find_next_image(s: &str) -> Option<usize> {
    let pos = s.find("![")?;
    if pos > 0 && s.as_bytes()[pos - 1] == b'[' {
        Some(pos - 1)
    } else {
        Some(pos)
    }
}

fn parse_md_image(s: &str) -> Option<MdImage> {
    if let Some(rest) = s.strip_prefix("[![") {
        return parse_badge(rest);
    }
    let rest = s.strip_prefix("![")?;
    let close_bracket = rest.find("](")?;
    let alt = &rest[..close_bracket];
    let after = &rest[close_bracket + 2..];
    let close_paren = after.find(')')?;
    let src = &after[..close_paren];
    if src.is_empty() {
        return None;
    }
    let total = 2 + close_bracket + 2 + close_paren + 1;
    Some(MdImage {
        src: src.to_string(),
        alt: alt.to_string(),
        consumed: total,
    })
}

fn parse_badge(rest: &str) -> Option<MdImage> {
    let alt_end = rest.find(']')?;
    let alt = &rest[..alt_end];
    let after_alt = &rest[alt_end + 1..];
    let inner_src = after_alt.strip_prefix('(')?;
    let src_end = inner_src.find(')')?;
    let src = &inner_src[..src_end];
    let after_inner = &inner_src[src_end + 1..];
    let after_bracket = after_inner.strip_prefix("](")?;
    let link_end = after_bracket.find(')')?;
    let total = BADGE_PREFIX_LEN + alt_end + 1 + 1 + src_end + 1 + 2 + link_end + 1;
    Some(MdImage {
        src: src.to_string(),
        alt: alt.to_string(),
        consumed: total,
    })
}
#[test]
fn parse_md_image_simple_image() {
    let input = "![alt text](path/to/image.png)";
    let img = parse_md_image(input).unwrap();
    assert_eq!(img.src, "path/to/image.png");
    assert_eq!(img.alt, "alt text");
    assert_eq!(img.consumed, input.len());
}

#[test]
fn parse_md_image_simple_with_file_uri() {
    let input = "![icon](file:///tmp/icon.png)";
    let img = parse_md_image(input).unwrap();
    assert_eq!(img.src, "file:///tmp/icon.png");
    assert_eq!(img.alt, "icon");
    assert_eq!(img.consumed, input.len());
}

#[test]
fn parse_md_image_badge_pattern() {
    let input = "[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)";
    let img = parse_md_image(input).unwrap();
    assert_eq!(img.src, "https://img.shields.io/badge/License-MIT-blue.svg");
    assert_eq!(img.alt, "License: MIT");
    assert_eq!(img.consumed, input.len());
}

#[test]
fn parse_md_image_badge_with_url_link() {
    let input =
        "[![CI](https://github.com/org/repo/badge.svg)](https://github.com/org/repo/actions)";
    let img = parse_md_image(input).unwrap();
    assert_eq!(img.src, "https://github.com/org/repo/badge.svg");
    assert_eq!(img.alt, "CI");
    assert_eq!(img.consumed, input.len());
}

#[test]
fn parse_md_image_consumed_allows_continuation() {
    let input = "[![A](https://a.svg)](link1) ![B](https://b.png)";
    let first = parse_md_image(input).unwrap();
    assert_eq!(first.alt, "A");
    let remainder = &input[first.consumed..];
    let trimmed = remainder.trim_start();
    let second = parse_md_image(trimmed).unwrap();
    assert_eq!(second.alt, "B");
    assert_eq!(second.src, "https://b.png");
}

#[test]
fn parse_md_image_empty_src_returns_none() {
    assert!(parse_md_image("![alt]()").is_none());
}

#[test]
fn parse_md_image_plain_text_returns_none() {
    assert!(parse_md_image("just plain text").is_none());
}

#[test]
fn parse_md_image_incomplete_badge_returns_none() {
    assert!(parse_md_image("[![alt](src)](").is_none());
}

#[test]
fn find_next_image_simple() {
    assert_eq!(find_next_image("hello ![img](src)"), Some(6));
}

#[test]
fn find_next_image_badge() {
    assert_eq!(find_next_image("[![badge](url)](link)"), Some(0));
}

#[test]
fn find_next_image_badge_before_simple() {
    assert_eq!(
        find_next_image("[![badge](url)](link) ![img](src)"),
        Some(0)
    );
}

#[test]
fn find_next_image_no_image() {
    assert_eq!(find_next_image("no images here"), None);
}

#[test]
fn find_next_image_with_preceding_text() {
    assert_eq!(
        find_next_image("text before [![badge](url)](link)"),
        Some(12)
    );
}
