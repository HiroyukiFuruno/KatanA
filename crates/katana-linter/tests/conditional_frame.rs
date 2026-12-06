use katana_linter::rules::ConditionalFrameOps;

#[test]
fn reports_each_conditional_frame_with_its_guidance() {
    let source = "fn render() {\nui.selectable_label(false, \"x\");\nui.selectable_value(&mut x, 1, \"x\");\nui.menu_button(\"x\", |ui| {});\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("view.rs");
    std::fs::write(&path, source).unwrap();
    let syntax = syn::parse_file(source).unwrap();
    let violations = ConditionalFrameOps::lint(&path, &syntax);
    assert_eq!(violations.len(), 3);
    assert!(violations[0].message.contains("selectable(selected, text)"));
    assert!(
        violations[1]
            .message
            .contains("selectable(val == variant, text)")
    );
    assert!(violations[2].message.contains("menu_button shows a frame"));
    assert_eq!(
        violations.iter().map(|v| v.line).collect::<Vec<_>>(),
        [2, 3, 4]
    );
}

#[test]
fn accepts_existing_suppression_and_canonical_wrapper() {
    let source =
        "fn render() {\n/// WHY: allow(conditional_frame)\nui.menu_button(\"x\", |ui| {});\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("view.rs");
    std::fs::write(&path, source).unwrap();
    let syntax = syn::parse_file(source).unwrap();
    assert!(ConditionalFrameOps::lint(&path, &syntax).is_empty());
    assert!(
        ConditionalFrameOps::lint(std::path::Path::new("widgets/menu_button/mod.rs"), &syntax)
            .is_empty()
    );
}
