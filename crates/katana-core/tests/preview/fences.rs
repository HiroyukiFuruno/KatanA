#[test]
fn mermaid_fence_is_split_into_diagram_section() {
    let src = "before\n```mermaid\ngraph TD; A-->B\n```\nafter";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert_eq!(sections.len(), 3);
    assert!(matches!(sections[0], PreviewSection::Markdown(_, _)));
    assert!(matches!(
        sections[1],
        PreviewSection::Diagram {
            kind: DiagramKind::Mermaid,
            ..
        }
    ));
    assert!(matches!(sections[2], PreviewSection::Markdown(_, _)));
}

#[test]
fn unknown_fence_remains_as_markdown() {
    let src = "intro\n```rust\nfn main() {}\n```\nfin";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert!(
        sections
            .iter()
            .all(|s| matches!(s, PreviewSection::Markdown(_, _)))
    );
}

#[test]
fn multiple_diagrams_are_split_correctly() {
    let src = "A\n```mermaid\ngraph TD; A-->B\n```\nB\n```drawio\n<mxGraphModel/>\n```\nC";
    let sections = PreviewSectionOps::split_into_sections(src);
    let diagram_count = sections
        .iter()
        .filter(|s| matches!(s, PreviewSection::Diagram { .. }))
        .count();
    assert_eq!(diagram_count, 2);
}

#[test]
fn diagram_without_closing_fence_remains_as_markdown() {
    let src = "before\n```mermaid\ngraph TD; A-->B";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert!(
        sections
            .iter()
            .all(|s| matches!(s, PreviewSection::Markdown(_, _)))
    );
}

#[test]
fn markdown_if_fence_ends_without_newline() {
    let src = "text\n```";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert!(
        sections
            .iter()
            .all(|s| matches!(s, PreviewSection::Markdown(_, _)))
    );
}

#[test]
fn diagram_fence_at_start_of_file_is_detected() {
    let src = "```mermaid\ngraph TD; A-->B\n```\n";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert_eq!(sections.len(), 1);
    assert!(matches!(
        sections[0],
        PreviewSection::Diagram {
            kind: DiagramKind::Mermaid,
            ..
        }
    ));
}

#[test]
fn diagram_fence_at_start_with_trailing_text() {
    let src = "```mermaid\ngraph TD; A-->B\n```\nSome text after";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert_eq!(sections.len(), 2);
    assert!(matches!(
        sections[0],
        PreviewSection::Diagram {
            kind: DiagramKind::Mermaid,
            ..
        }
    ));
    assert!(matches!(sections[1], PreviewSection::Markdown(_, _)));
}
