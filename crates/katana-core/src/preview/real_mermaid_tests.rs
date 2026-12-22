use super::super::*;

#[test]
fn real_mermaid_after_non_diagram_fence_is_still_rendered() {
    let md = "````markdown\n```mermaid\ngraph TD\nA --> B\n```\n````\n\n```mermaid\ngraph TD\nC --> D\n```";
    let sections = PreviewSectionOps::split_into_sections(md);
    let kinds: Vec<_> = sections
        .iter()
        .map(|s| match s {
            PreviewSection::Markdown(_, _) => "Markdown",
            PreviewSection::Diagram { .. } => "Diagram",
            PreviewSection::LocalImage { .. } => "LocalImage",
        })
        .collect();
    assert!(kinds.contains(&"Diagram"));
}
