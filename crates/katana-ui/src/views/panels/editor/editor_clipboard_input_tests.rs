#[test]
fn empty_paste_after_text_edit_does_not_request_clipboard_image_ingest() {
    let events = vec![egui::Event::Paste(String::new())];
    assert!(!EditorLogicOps::should_ingest_clipboard_image_paste(
        true, false, &events
    ));
}

#[test]
fn text_paste_does_not_request_clipboard_image_ingest() {
    let events = vec![egui::Event::Paste("text".to_string())];
    assert!(!EditorLogicOps::should_ingest_clipboard_image_paste(
        true, false, &events
    ));
}

#[test]
fn image_file_url_paste_requests_clipboard_image_ingest() {
    let events = vec![egui::Event::Paste(
        "file:///Users/me/Pictures/cat%20photo.PNG".to_string(),
    )];
    assert!(EditorLogicOps::should_ingest_clipboard_image_paste(
        true, false, &events
    ));
}

#[test]
fn non_image_file_url_paste_remains_text_paste() {
    let events = vec![egui::Event::Paste(
        "file:///Users/me/Documents/note.md".to_string(),
    )];
    assert!(!EditorLogicOps::should_ingest_clipboard_image_paste(
        true, false, &events
    ));
}

#[test]
fn command_v_after_text_edit_does_not_request_clipboard_image_ingest() {
    let mut modifiers = egui::Modifiers::NONE;
    modifiers.command = true;
    let events = vec![egui::Event::Key {
        key: egui::Key::V,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }];
    assert!(!EditorLogicOps::should_ingest_clipboard_image_paste(
        true, false, &events
    ));
}
