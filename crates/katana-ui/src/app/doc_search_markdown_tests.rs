    /* --- Markdown Awareness Tests --- */

    #[test]
    fn search_skips_link_urls() {
        let buffer = "[KatanA](https://github.com/KatanA/KatanA)";
        /* WHY: Should find only 1 "KatanA" (in the label), not 3 (label + 2 in URL). */
        let matches = DocSearchOps::compute_matches("KatanA", buffer);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], 1..7);  /* WHY: "KatanA" inside [] */
    }

    #[test]
    fn search_skips_image_src() {
        let buffer = "![KatanA Logo](katana.png)";
        /* WHY: Should find "KatanA" in alt text, but skip it in filename if it matched. */
        let matches = DocSearchOps::compute_matches("KatanA", buffer);
        assert_eq!(matches.len(), 1);
    }

    #[test]
    fn search_finds_matches_in_code_blocks() {
        let buffer = "```rust\nlet x = \"katana\";\n```";
        let matches = DocSearchOps::compute_matches("katana", buffer);
        assert_eq!(matches.len(), 1);
    }

    #[test]
    fn search_finds_matches_in_list_items() {
        let buffer = "- Item with katana\n- Another katana";
        let matches = DocSearchOps::compute_matches("katana", buffer);
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn search_skips_html_attributes() {
        let buffer = "<span class=\"katana\">some text</span>";
        /* WHY: Should find nothing if we skip Event::Html and "katana" is only in class. */
        let matches = DocSearchOps::compute_matches("katana", buffer);
        assert_eq!(matches.len(), 0);
    }
