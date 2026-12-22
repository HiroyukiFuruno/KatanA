use katana_core::markdown::diagram::DiagramKind;
use katana_core::preview::*;

#[test]
fn plain_markdown_becomes_one_section() {
    let src = "# Hello\n\nWorld";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert_eq!(sections.len(), 1);
    assert!(matches!(sections[0], PreviewSection::Markdown(_, _)));
}

#[test]
fn standalone_image_becomes_image_section() {
    let sections = PreviewSectionOps::split_into_sections("![caption](a.png)");
    assert_eq!(sections.len(), 1);
    assert!(matches!(
        &sections[0],
        PreviewSection::LocalImage { path, alt, lines }
            if path == "a.png" && alt == "caption" && *lines == 1
    ));
}

#[test]
fn standalone_image_preserves_surrounding_markdown() {
    let sections = PreviewSectionOps::split_into_sections("before\n\n![caption](a.png)\n\nafter");
    assert_eq!(sections.len(), 3);
    assert!(matches!(&sections[0], PreviewSection::Markdown(text, _) if text.contains("before")));
    assert!(matches!(&sections[1], PreviewSection::LocalImage { path, .. } if path == "a.png"));
    assert!(matches!(&sections[2], PreviewSection::Markdown(text, _) if text.contains("after")));
}

#[test]
fn preview_section_is_cloned() {
    let src = "text";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert_eq!(sections.len(), 1);
    let s2 = sections[0].clone();
    assert!(matches!(s2, PreviewSection::Markdown(_, _)));
}

#[test]
fn footnotes_are_extracted_and_appended_to_the_very_end() {
    let src = "\
A paragraph with a reference [^1].

```mermaid
graph TD; A-->B
```

[^1]: This is the footnote definition.

More text here.";

    let sections = PreviewSectionOps::split_into_sections(src);

    // We expect 3 sections:
    // 1: Markdown ("A paragraph with a reference [^1].\n\n\n")
    // 2: Diagram (mermaid)
    // 3: Markdown ("\n\n\nMore text here.\n\n[^1]: This is the footnote definition.\n")

    assert_eq!(sections.len(), 3);

    let PreviewSection::Markdown(ref first_md, _) = sections[0] else {
        panic!("Expected first section to be markdown");
    };
    assert!(first_md.contains("[^1]"));
    assert!(first_md.contains("[^1]:")); // Definition is now appended to ALL Markdown sections

    let PreviewSection::Diagram { .. } = sections[1] else {
        panic!("Expected second section to be diagram");
    };

    let PreviewSection::Markdown(ref last_md, _) = sections[2] else {
        panic!("Expected third section to be markdown");
    };

    assert!(last_md.contains("More text here."));
    // The definition should have been moved to the very end of the final section
    assert!(last_md.contains("[^1]: This is the footnote definition.\n"));
}
