#[test]
fn html_export_uses_unique_mermaid_svg_ids_for_multiple_diagrams() {
    let _guard = RENDER_ENV_LOCK.lock().unwrap();
    if mermaid_runtime_is_missing() {
        return;
    }
    let output = MarkdownRenderOps::render_with_katana_renderer(
        r#"
```mermaid
graph TD; A-->B
```

```mermaid
graph TD; C-->D
```
"#,
    )
    .unwrap();

    let ids = inline_svg_ids(&output.html);
    assert_eq!(ids.len(), 2);
    assert_unique_inline_svg_ids(&ids);
}

#[test]
fn mermaid_fixture_html_export_uses_unique_inline_svg_ids() {
    let _guard = RENDER_ENV_LOCK.lock().unwrap();
    if mermaid_runtime_is_missing() {
        return;
    }
    let output = MarkdownRenderOps::render_with_katana_renderer(include_str!(
        "../../../../assets/fixtures/sample_mermaid.md"
    ))
    .unwrap();

    let ids = inline_svg_ids(&output.html);
    assert!(
        ids.len() >= 28,
        "assets/fixtures/sample_mermaid.md should render the supported Mermaid diagrams as inline SVG"
    );
    assert_unique_inline_svg_ids(&ids);
}

fn inline_svg_ids(html: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut position = 0;
    while let Some(start_offset) = html[position..].find("<svg") {
        let start = position + start_offset;
        let Some(open_end_offset) = html[start..].find('>') else {
            break;
        };
        let open_end = start + open_end_offset;
        if let Some(id) = inline_svg_id(&html[start..open_end]) {
            ids.push(id);
        }
        position = open_end;
    }
    ids
}

fn inline_svg_id(open_tag: &str) -> Option<String> {
    let marker = r#"id=""#;
    let start = open_tag.find(marker)? + marker.len();
    let end = start + open_tag[start..].find('"')?;
    Some(open_tag[start..end].to_string())
}

fn assert_unique_inline_svg_ids(ids: &[String]) {
    let mut seen = HashSet::new();
    for id in ids {
        assert!(
            seen.insert(id),
            "HTML inline SVG must not duplicate Mermaid id `{id}` because marker and style references collide"
        );
    }
}
