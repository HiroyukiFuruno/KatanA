use super::*;

#[test]
fn input_assist_code_block_button_updates_editor_buffer() {
    let mut harness = setup_harness();
    harness.step();
    open_code_only_document(
        &mut harness,
        "katana_test_authoring_toolbar",
        "authoring.md",
        "alpha",
    );

    click_code_editor_input(&mut harness);
    harness.run_steps(5);

    let code_block_buttons: Vec<_> = harness
        .query_all_by_role_and_label(Role::Button, "Code Block")
        .collect();
    assert_eq!(
        code_block_buttons.len(),
        1,
        "there should be exactly one visible Code Block button before clicking"
    );
    code_block_buttons[0].click();
    harness.run_steps(5);

    let menu_item = harness
        .query_by_role_and_label(Role::Button, "text")
        .expect("code block kind menu should open after clicking the input assist code icon");
    menu_item.click();
    harness.run_steps(5);

    let buffer = harness
        .state()
        .app_state_for_test()
        .active_document()
        .expect("document should stay active")
        .buffer
        .clone();

    assert!(
        buffer.contains("```text"),
        "input assist code block action should update the editor buffer, got: {buffer:?}"
    );
}

#[test]
fn code_block_kind_menu_closes_when_editor_is_clicked() {
    let mut harness = setup_harness();
    harness.step();
    open_code_only_document(
        &mut harness,
        "katana_test_authoring_menu_blur",
        "authoring.md",
        "alpha",
    );

    click_code_editor_input(&mut harness);
    harness.run_steps(5);

    harness
        .query_by_role_and_label(Role::Button, "Code Block")
        .expect("Code Block button should be visible")
        .click();
    harness.run_steps(5);
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "text")
            .is_some(),
        "code block kind menu should be open before clicking outside"
    );

    harness.event(egui::Event::PointerButton {
        pos: egui::pos2(24.0, 24.0),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.step();
    harness.event(egui::Event::PointerButton {
        pos: egui::pos2(24.0, 24.0),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(5);

    assert!(
        harness
            .query_by_role_and_label(Role::Button, "text")
            .is_none(),
        "code block kind menu should close after the editor is clicked"
    );
}
