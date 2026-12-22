    /* --- Match calculation tests --- */

    #[test]
    fn empty_query_produces_no_matches() {
        let matches = DocSearchOps::compute_matches("", "hello world");
        assert!(matches.is_empty());
    }

    #[test]
    fn simple_match_returns_correct_char_range() {
        let matches = DocSearchOps::compute_matches("world", "hello world");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], 6..11);
    }

    #[test]
    fn multiple_matches_found() {
        let matches = DocSearchOps::compute_matches("a", "abracadabra");
        assert_eq!(matches.len(), 5);
    }

    #[test]
    fn case_insensitive_matching() {
        let matches = DocSearchOps::compute_matches("hello", "Hello HELLO hello");
        assert_eq!(matches.len(), 3);
    }

    #[test]
    fn multibyte_char_offsets_are_char_based() {
        /* WHY: "\u{3042}\u{3044}\u{3046}" is 3 chars (9 bytes). "Search" at char index 3, NOT byte index 9. */
        let matches =
            DocSearchOps::compute_matches("Search", "\u{3042}\u{3044}\u{3046}Search");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], 3..9);
    }

    #[test]
    fn search_finds_matches_in_headings() {
        let buffer = "# Hello KatanA";
        let matches = DocSearchOps::compute_matches("KatanA", buffer);
        assert_eq!(matches.len(), 1);
    }

    #[test]
    fn match_at_end_of_content() {
        let matches = DocSearchOps::compute_matches("end", "the end");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], 4..7);
    }

    #[test]
    fn match_at_start_of_content() {
        let matches = DocSearchOps::compute_matches("start", "start here");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], 0..5);
    }

    #[test]
    fn no_match_returns_empty() {
        let matches = DocSearchOps::compute_matches("xyz", "hello world");
        assert!(matches.is_empty());
    }
