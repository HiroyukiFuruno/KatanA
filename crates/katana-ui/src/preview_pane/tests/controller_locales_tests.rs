#[test]
fn i18n_diagram_controller_fields_exist() {
    let msgs: crate::i18n::I18nMessages =
        serde_json::from_str(include_str!("../../../locales/en.json")).unwrap();
    let dc = &msgs.preview.diagram_controller;
    assert!(!dc.pan_up.is_empty());
    assert!(!dc.pan_down.is_empty());
    assert!(!dc.pan_left.is_empty());
    assert!(!dc.pan_right.is_empty());
    assert!(!dc.zoom_in.is_empty());
    assert!(!dc.zoom_out.is_empty());
    assert!(!dc.reset.is_empty());
    assert!(!dc.fullscreen.is_empty());
    assert!(!dc.close.is_empty());
}

#[test]
fn i18n_diagram_controller_ja() {
    let msgs: crate::i18n::I18nMessages =
        serde_json::from_str(include_str!("../../../locales/ja.json")).unwrap();
    let dc = &msgs.preview.diagram_controller;
    assert_eq!(dc.pan_up, "\u{4e0a}\u{3078}\u{79fb}\u{52d5}");
    assert_eq!(
        dc.reset,
        "\u{521d}\u{671f}\u{4f4d}\u{7f6e}\u{30fb}\u{30b5}\u{30a4}\u{30ba}\u{306b}\u{30ea}\u{30bb}\u{30c3}\u{30c8}"
    );
    assert_eq!(dc.fullscreen, "\u{5168}\u{753b}\u{9762}\u{8868}\u{793a}");
}
