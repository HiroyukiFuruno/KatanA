use super::super::*;

#[test]
fn test_split_with_mixed_diagram_and_image() {
    let md = "```mermaid\ngraph TD\nA-->B\n```\n![alt](url)\nText";
    let sections = PreviewSectionOps::split_into_sections(md);
    assert_eq!(sections.len(), 2);
    assert!(matches!(
        sections[0],
        PreviewSection::Diagram {
            kind: crate::markdown::diagram::DiagramKind::Mermaid,
            ..
        }
    ));
    assert!(matches!(sections[1], PreviewSection::Markdown(_, _)));
}
