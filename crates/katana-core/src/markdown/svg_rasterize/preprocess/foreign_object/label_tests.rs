use super::*;

#[test]
fn converts_right_aligned_label_to_end_anchor() {
    let output = to_svg_text(concat!(
        r#"<foreignObject x="10" y="20" width="80" height="24">"#,
        r#"<div xmlns="http://www.w3.org/1999/xhtml" "#,
        r#"style="text-align: right; color: #fff;">Right</div></foreignObject>"#
    ))
    .unwrap();

    assert!(output.contains(r#"x="90""#));
    assert!(output.contains(r#"text-anchor="end""#));
}

#[test]
fn converts_left_aligned_label_to_start_anchor() {
    let output = to_svg_text(concat!(
        r#"<foreignObject x="10" y="20" width="80" height="0">"#,
        r#"<div xmlns="http://www.w3.org/1999/xhtml" "#,
        r#"style="text-align: left; font-size: 12px;">Left</div></foreignObject>"#
    ))
    .unwrap();

    assert!(output.contains(r#"x="10""#));
    assert!(output.contains(r#"y="32""#));
    assert!(output.contains(r#"text-anchor="start""#));
}

#[test]
fn converts_center_aligned_label_to_middle_anchor() {
    let output = to_svg_text(concat!(
        r#"<foreignObject x="10" y="20" width="80" height="24">"#,
        r#"<div xmlns="http://www.w3.org/1999/xhtml" "#,
        r#"style="text-align: center;">Center</div></foreignObject>"#
    ))
    .unwrap();

    assert!(output.contains(r#"x="50""#));
    assert!(output.contains(r#"text-anchor="middle""#));
}

#[test]
fn uses_nested_fill_attribute_when_style_color_is_missing() {
    let output = to_svg_text(concat!(
        r#"<foreignObject x="0" y="0" width="20" height="20">"#,
        r#"<div xmlns="http://www.w3.org/1999/xhtml">"#,
        r##"<span fill="#123456">Nested</span><!-- ignored --></div></foreignObject>"##
    ))
    .unwrap();

    assert!(output.contains(r##"fill="#123456""##));
    assert!(output.contains(">Nested<"));
}

#[test]
fn normalizes_line_breaks_in_label_text() {
    let output = to_svg_text(concat!(
        r#"<foreignObject x="0" y="0" width="80" height="20">"#,
        r#"<div xmlns="http://www.w3.org/1999/xhtml">First<br/>Second</div>"#,
        r#"</foreignObject>"#
    ))
    .unwrap();

    assert!(output.contains(">First Second<"));
}
