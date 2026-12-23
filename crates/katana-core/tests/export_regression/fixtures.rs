fn pdf_page_count(bytes: &[u8]) -> usize {
    String::from_utf8_lossy(bytes)
        .matches("/Type /Page /Parent")
        .count()
}

fn sample_export_markdown() -> &'static str {
    r#"# Export Sample

Generated Markdown is converted without Chrome or Chromium.

```mermaid
graph TD
    A[Diagram label] --> B[Done]
```
"#
}

fn long_export_markdown() -> String {
    let mut body = String::new();
    for index in 1..=120 {
        body.push_str(&format!(
            "PDF pagination regression line {index}: exported content stays readable.\n\n"
        ));
    }
    format!("# Long Export\n\n{body}")
}
