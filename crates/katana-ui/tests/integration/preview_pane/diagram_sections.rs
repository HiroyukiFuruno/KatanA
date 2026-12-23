use super::*;

#[test]
fn buffer_with_diagrams_immediately_updates_markdown_portion_only() {
    /* WHY: Verify that full_render correctly handles multi-step rendering:
     * Markdown text portion remains responsive while complex diagrams (Mermaid) are in 'Pending' state. */
    let mut pane = PreviewPane::default();

    let source = "# Title\n```mermaid\ngraph TD; A-->B\n```\n## Footer";
    pane.full_render(
        source,
        std::path::Path::new("/tmp/test.md"),
        Arc::new(InMemoryCacheService::default()),
        false,
        4,
    );

    assert!(pane.sections.len() >= 3);
    assert!(matches!(pane.sections[1], RenderedSection::Pending { .. }));

    let modified = "# Updated Title\n```mermaid\ngraph TD; A-->B\n```\n## Updated Footer";
    pane.update_markdown_sections(modified, std::path::Path::new("/tmp/test.md"));

    let texts = markdown_texts(&pane.sections);
    assert!(texts.iter().any(|t| t.contains("Updated Title")));
    assert!(texts.iter().any(|t| t.contains("Updated Footer")));
}

#[test]
fn full_render_splits_sections_correctly() {
    /* WHY: Verify that diagrams (Mermaid blocks) are correctly identified and isolated into their own sections,
     * separating preceding and following markdown. */
    let mut pane = PreviewPane::default();

    let source = "Before\n```mermaid\ngraph TD; A-->B\n```\nAfter";
    pane.full_render(
        source,
        std::path::Path::new("/tmp/test.md"),
        Arc::new(InMemoryCacheService::default()),
        false,
        4,
    );

    assert_eq!(pane.sections.len(), 3);
    assert!(matches!(pane.sections[0], RenderedSection::Markdown(_, _)));
    assert!(matches!(pane.sections[1], RenderedSection::Pending { .. }));
    assert!(matches!(pane.sections[2], RenderedSection::Markdown(_, _)));
}

#[test]
fn buffer_without_diagrams_does_not_generate_pending_sections() {
    /* WHY: Optimization check: Verify that if no complex diagrams are present, all sections are plain Markdown immediately. */
    let mut pane = PreviewPane::default();

    pane.full_render(
        "# Pure Markdown\n\nNo diagrams here.",
        std::path::Path::new("/tmp/test.md"),
        Arc::new(InMemoryCacheService::default()),
        false,
        4,
    );

    assert!(
        pane.sections
            .iter()
            .all(|s| matches!(s, RenderedSection::Markdown(_, _)))
    );
    assert!(
        !pane
            .sections
            .iter()
            .any(|s| matches!(s, RenderedSection::Pending { .. }))
    );
}
