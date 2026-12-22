use super::*;

#[path = "real_mermaid_tests.rs"]
mod real_mermaid_tests;
#[path = "sourcepos_tests.rs"]
mod sourcepos_tests;
#[path = "split_mixed_tests.rs"]
mod split_mixed_tests;

#[cfg(test)]
mod split_tests {
    use super::*;

    #[test]
    fn test_split_with_relaxed_math_spacing() {
        let md = "Here is some math: $ E = mc^2 $ and a plain text test $ 500 $ 10.";
        let sections = PreviewSectionOps::split_into_sections(md);
        assert_eq!(sections.len(), 1);
        if let PreviewSection::Markdown(text, _) = &sections[0] {
            /* WHY: split_sections does not process math — text is passed as-is to downstream rendering. */
            assert!(text.contains("$ E = mc^2 $"));
            assert!(text.contains("$ 500 $ 10."));
        } else {
            panic!("Expected Markdown section");
        }
    }

    #[test]
    fn nested_mermaid_inside_markdown_fence_is_not_rendered_as_diagram() {
        /* WHY: A ```markdown fence wrapping a ```mermaid block must not cause the inner
         * mermaid to be extracted as a Diagram section. The outer fence is not a recognized
         * diagram kind, so the entire outer fence (opening + body + closing) must be consumed
         * as plain Markdown text. */
        let md = "Before\n\
                  ```markdown\n\
                  ```mermaid\n\
                  graph TD\n\
                      A[Start] --> B[End]\n\
                  ```\n\
                  ```\n\
                  After";
        let sections = PreviewSectionOps::split_into_sections(md);
        /* The whole document is one Markdown section — no Diagram sections. */
        assert_eq!(
            sections.len(),
            1,
            "Expected 1 Markdown section, got {}: {:?}",
            sections.len(),
            sections
                .iter()
                .map(|s| match s {
                    PreviewSection::Markdown(_, _) => "Markdown",
                    PreviewSection::Diagram { .. } => "Diagram",
                    PreviewSection::LocalImage { .. } => "LocalImage",
                })
                .collect::<Vec<_>>()
        );
        assert!(matches!(sections[0], PreviewSection::Markdown(_, _)));
    }

    #[test]
    fn empty_mermaid_backtick_fence_stays_markdown() {
        let md = "Before\n\
                  ```mermaid\n\
                    \n\
                  ```\n\
                  After";
        let sections = PreviewSectionOps::split_into_sections(md);

        assert_eq!(sections.len(), 1);
        assert!(matches!(sections[0], PreviewSection::Markdown(_, _)));
        if let PreviewSection::Markdown(text, _) = &sections[0] {
            assert!(text.contains("```mermaid"));
            assert!(text.contains("After"));
        }
    }

    #[test]
    fn empty_mermaid_tilde_fence_stays_markdown() {
        let md = "Before\n\
                  ~~~mermaid\n\
                    \n\
                  ~~~\n\
                  After";
        let sections = PreviewSectionOps::split_into_sections(md);

        assert_eq!(sections.len(), 1);
        assert!(matches!(sections[0], PreviewSection::Markdown(_, _)));
        if let PreviewSection::Markdown(text, _) = &sections[0] {
            assert!(text.contains("~~~mermaid"));
            assert!(text.contains("After"));
        }
    }

    #[test]
    fn zenuml_mermaid_fence_renders_as_diagram() {
        let md = "Before\n\
                  ```mermaid\n\
                  zenuml\n\
                      title Order Service\n\
                  ```\n\
                  After";
        let sections = PreviewSectionOps::split_into_sections(md);

        assert_eq!(sections.len(), 3);
        assert!(matches!(sections[0], PreviewSection::Markdown(_, _)));
        assert!(matches!(
            sections[1],
            PreviewSection::Diagram {
                kind: crate::markdown::diagram::DiagramKind::Mermaid,
                ..
            }
        ));
        assert!(matches!(sections[2], PreviewSection::Markdown(_, _)));
    }

    #[test]
    fn table_followed_by_alert_stays_in_same_markdown_section() {
        /* WHY: A table immediately followed by a blockquote alert must remain in the same
         * Markdown section so that the rendering pipeline sees both elements together.
         * No diagram fences are involved; the entire document should be one Markdown section. */
        let md = "| A | B |\n\
                  |---|---|\n\
                  | 1 | 2 |\n\
                  \n\
                  > [!TIP]\n\
                  > This is a tip.";
        let sections = PreviewSectionOps::split_into_sections(md);
        assert_eq!(
            sections.len(),
            1,
            "Expected 1 Markdown section, got {}",
            sections.len()
        );
        assert!(matches!(sections[0], PreviewSection::Markdown(_, _)));
        if let PreviewSection::Markdown(text, _) = &sections[0] {
            assert!(text.contains("| A | B |"), "Table header missing");
            assert!(text.contains("> [!TIP]"), "Alert header missing");
        }
    }

    #[test]
    fn nested_mermaid_inside_four_backtick_fence_is_not_rendered_as_diagram() {
        /* WHY: CommonMark allows nesting a 3-backtick code block inside a 4-backtick fence.
         * The outer ````markdown fence must be consumed in full, so the inner ```mermaid
         * is never extracted as a Diagram section. */
        let md = "Text before\n\
                  ````markdown\n\
                  ```mermaid\n\
                  graph TD\n\
                      A --> B\n\
                  ```\n\
                  ````\n\
                  Text after";
        let sections = PreviewSectionOps::split_into_sections(md);
        assert_eq!(
            sections.len(),
            1,
            "Expected 1 Markdown section (4-backtick outer fence), got {}: {:?}",
            sections.len(),
            sections
                .iter()
                .map(|s| match s {
                    PreviewSection::Markdown(_, _) => "Markdown",
                    PreviewSection::Diagram { .. } => "Diagram",
                    PreviewSection::LocalImage { .. } => "LocalImage",
                })
                .collect::<Vec<_>>()
        );
        assert!(matches!(sections[0], PreviewSection::Markdown(_, _)));
    }
}
