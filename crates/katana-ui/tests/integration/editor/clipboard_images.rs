use super::*;

#[test]
fn clipboard_image_file_url_paste_queues_image_ingest_action() {
    let mut harness = setup_harness();
    harness.step();
    open_code_only_document(
        &mut harness,
        "katana_test_clipboard_file_url",
        "clipboard_file_url.md",
        "alpha",
    );

    click_code_editor_input(&mut harness);
    harness.run_steps(5);

    harness.event(egui::Event::Paste(
        "file:///tmp/katana%20clipboard%20image.PNG".to_string(),
    ));
    harness.step();

    assert!(
        matches!(
            harness.state().pending_action_for_test(),
            AppAction::IngestClipboardImage
        ),
        "image file URL paste in the focused code editor should queue clipboard image ingestion"
    );
}

#[test]
#[ignore = "uses the current OS clipboard; run manually while an image is copied"]
fn live_clipboard_image_shortcut_inserts_markdown_from_current_os_clipboard() {
    let mut harness = setup_harness();
    harness.step();
    open_code_only_document(
        &mut harness,
        "katana_test_live_clipboard_shortcut",
        "clipboard_live.md",
        "alpha",
    );

    harness
        .get_by(|node| {
            node.role() == Role::MultilineTextInput && node.value().as_deref() == Some("alpha")
        })
        .click();
    harness.run_steps(5);

    let mut modifiers = egui::Modifiers::NONE;
    modifiers.command = true;
    harness.event(egui::Event::Key {
        key: egui::Key::V,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    });
    harness.run_steps(10);

    let buffer = harness
        .state()
        .app_state_for_test()
        .active_document()
        .expect("document should stay active")
        .buffer
        .clone();

    assert!(
        buffer.contains("![](./asset/img/"),
        "Command+V should read the OS clipboard image and insert markdown, got: {buffer:?}"
    );
}
