    /* --- Navigation: next --- */

    #[test]
    fn next_increments_active_index() {
        let matches = DocSearchOps::compute_matches("a", "a b a b a");
        assert_eq!(matches.len(), 3);

        let result = DocSearchOps::navigate_next(&matches, 0, "a b a b a").unwrap();
        assert_eq!(result.new_active_index, 1);

        let result = DocSearchOps::navigate_next(&matches, 1, "a b a b a").unwrap();
        assert_eq!(result.new_active_index, 2);
    }

    #[test]
    fn next_wraps_around_to_first() {
        let matches = DocSearchOps::compute_matches("x", "x y x");
        assert_eq!(matches.len(), 2);

        let result = DocSearchOps::navigate_next(&matches, 1, "x y x").unwrap();
        assert_eq!(result.new_active_index, 0);
        assert!(
            result.scroll_to_line.is_some(),
            "Wrap-around must set scroll target"
        );
    }

    #[test]
    fn next_on_empty_matches_is_none() {
        let result = DocSearchOps::navigate_next(&[], 0, "");
        assert!(result.is_none());
    }

    #[test]
    fn next_single_match_wraps_to_self() {
        let matches = DocSearchOps::compute_matches("x", "x");
        let result = DocSearchOps::navigate_next(&matches, 0, "x").unwrap();
        assert_eq!(result.new_active_index, 0);
        assert_eq!(result.scroll_to_line, Some(0));
    }

    /* --- Navigation: prev --- */

    #[test]
    fn prev_wraps_around_to_last() {
        let matches = DocSearchOps::compute_matches("x", "x y x");
        assert_eq!(matches.len(), 2);

        let result = DocSearchOps::navigate_prev(&matches, 0, "x y x").unwrap();
        assert_eq!(result.new_active_index, 1);
        assert!(
            result.scroll_to_line.is_some(),
            "Wrap-around must set scroll target"
        );
    }

    #[test]
    fn prev_decrements_active_index() {
        let matches = DocSearchOps::compute_matches("a", "a b a b a");

        let result = DocSearchOps::navigate_prev(&matches, 2, "a b a b a").unwrap();
        assert_eq!(result.new_active_index, 1);

        let result = DocSearchOps::navigate_prev(&matches, 1, "a b a b a").unwrap();
        assert_eq!(result.new_active_index, 0);
    }

    #[test]
    fn prev_on_empty_matches_is_none() {
        let result = DocSearchOps::navigate_prev(&[], 0, "");
        assert!(result.is_none());
    }

    /* --- Navigation: scroll target line --- */

    #[test]
    fn scroll_target_points_to_correct_line() {
        let buffer = "line0\nmatch on line1\nline2\nmatch on line3";
        let matches = DocSearchOps::compute_matches("match", buffer);
        assert_eq!(matches.len(), 2);

        /* WHY: First match is on line 1 */
        let result = DocSearchOps::navigate_next(&matches, 0, buffer).unwrap();
        assert_eq!(result.scroll_to_line, Some(3), "Second match on line 3");

        /* WHY: Prev from first should wrap to last (line 3) */
        let result = DocSearchOps::navigate_prev(&matches, 0, buffer).unwrap();
        assert_eq!(result.scroll_to_line, Some(3), "Last match on line 3");
    }

    #[test]
    fn scroll_target_for_first_line() {
        let buffer = "match here\nline1\nline2";
        let matches = DocSearchOps::compute_matches("match", buffer);

        let result = DocSearchOps::navigate_prev(&matches, 0, buffer).unwrap();
        assert_eq!(result.new_active_index, 0);
        assert_eq!(result.scroll_to_line, Some(0), "First line");
    }
