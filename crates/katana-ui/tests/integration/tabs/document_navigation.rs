use super::*;

#[test]
fn document_tabs_can_still_be_reordered_by_dragging() {
    let mut harness = setup_harness();
    harness.step();

    let workspace = fresh_temp_dir("katana_document_tab_drag");
    let a = workspace.join("a.md");
    let b = workspace.join("b.md");
    let c = workspace.join("c.md");
    std::fs::write(&a, "# A").unwrap();
    std::fs::write(&b, "# B").unwrap();
    std::fs::write(&c, "# C").unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(workspace));
    wait_for_workspace_load(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::OpenMultipleDocuments(vec![a, b, c]));
    harness.run_steps(20);

    let first_tab = document_tab_border(&harness, "a.md");
    let last_tab = document_tab_border(&harness, "c.md");
    let target = egui::pos2(last_tab.right() + 24.0, last_tab.center().y);

    harness.hover_at(first_tab.center());
    harness.step();
    harness.drag_at(first_tab.center());
    harness.step();
    harness.hover_at(target);
    harness.run_steps(3);
    harness.drop_at(target);
    harness.run_steps(10);

    let order = open_document_names(&mut harness);
    assert_eq!(order, ["b.md", "c.md", "a.md"]);
}

#[test]
fn shortcut_prev_from_first_scrolls_wrapped_last_tab_into_view() {
    let mut harness = setup_harness();
    harness.step();

    let document_names = open_many_document_tabs(&mut harness, "katana_prev_wrap_scroll", 14);
    harness.state_mut().trigger_action(AppAction::SelectPrevTab);
    harness.run_steps(20);

    let active_idx = harness.state_mut().app_state_mut().document.active_doc_idx;
    assert_eq!(active_idx, Some(document_names.len() - 1));
    assert_document_tab_visible(&harness, document_names.last().unwrap());
}

#[test]
fn shortcut_next_from_last_returns_scroll_to_first_tab_and_keeps_following() {
    let mut harness = setup_harness();
    harness.step();

    let document_names = open_many_document_tabs(&mut harness, "katana_next_wrap_scroll", 14);
    let last_path = {
        let state = harness.state_mut().app_state_mut();
        state
            .document
            .open_documents
            .last()
            .expect("last document")
            .path
            .clone()
    };
    harness
        .state_mut()
        .trigger_action(AppAction::SelectDocument(last_path));
    harness.run_steps(20);
    assert_document_tab_visible(&harness, document_names.last().unwrap());

    harness.state_mut().trigger_action(AppAction::SelectNextTab);
    harness.run_steps(20);
    assert_eq!(
        harness.state_mut().app_state_mut().document.active_doc_idx,
        Some(0)
    );
    assert_document_tab_visible(&harness, &document_names[0]);

    harness.state_mut().trigger_action(AppAction::SelectNextTab);
    harness.run_steps(20);
    assert_eq!(
        harness.state_mut().app_state_mut().document.active_doc_idx,
        Some(1)
    );
    assert_document_tab_visible(&harness, &document_names[1]);
}
