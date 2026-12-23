#[test]
fn char_index_to_line_at_start() {
    assert_eq!(EditorLogicOps::char_index_to_line("hello\nworld\n", 0), 0);
}

#[test]
fn char_index_to_line_middle() {
    assert_eq!(
        EditorLogicOps::char_index_to_line("line0\nline1\nline2\n", 6),
        1
    );
}

#[test]
fn char_index_to_line_end() {
    assert_eq!(EditorLogicOps::char_index_to_line("a\nb\nc\n", 5), 2);
}

#[test]
fn line_to_char_index_first_line() {
    assert_eq!(
        EditorLogicOps::line_to_char_index("hello\nworld\n", 0),
        Some(0)
    );
}

#[test]
fn line_to_char_index_second_line() {
    assert_eq!(
        EditorLogicOps::line_to_char_index("hello\nworld\n", 1),
        Some(6)
    );
}

#[test]
fn line_to_char_index_out_of_range() {
    assert_eq!(EditorLogicOps::line_to_char_index("hello\n", 5), None);
}

#[test]
fn line_range_to_char_range_single_line() {
    let buf = "line0\nline1\nline2\n";
    let result = EditorLogicOps::line_range_to_char_range(buf, 1, 1);
    assert_eq!(result, Some((6, 11)));
}

#[test]
fn line_range_to_char_range_multiple_lines() {
    let buf = "line0\nline1\nline2\n";
    let result = EditorLogicOps::line_range_to_char_range(buf, 0, 1);
    assert_eq!(result, Some((0, 11)));
}

#[test]
fn line_range_to_char_range_to_end() {
    let buf = "line0\nline1\nline2";
    let result = EditorLogicOps::line_range_to_char_range(buf, 2, 2);
    assert_eq!(result, Some((12, 17)));
}

#[test]
fn highlight_color_uses_themed_when_available() {
    /* WHY: Use selection color from visuals to avoid hardcoded-color lint */
    let custom = egui::Color32::PLACEHOLDER;
    assert_eq!(
        EditorLogicOps::current_line_highlight_color(true, Some(custom)),
        custom
    );
    assert_eq!(
        EditorLogicOps::hover_line_highlight_color(false, Some(custom)),
        custom
    );
}

#[test]
fn highlight_color_falls_back_for_dark_mode() {
    let color = EditorLogicOps::current_line_highlight_color(true, None);
    assert_ne!(color, egui::Color32::TRANSPARENT);
}

#[test]
fn highlight_color_falls_back_for_light_mode() {
    let color = EditorLogicOps::current_line_highlight_color(false, None);
    assert_ne!(color, egui::Color32::TRANSPARENT);
}
