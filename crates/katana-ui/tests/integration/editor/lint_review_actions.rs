use super::*;

#[test]
fn editor_diagnostic_fix_button_opens_lint_fix_review_tab() {
    let _guard = crate::integration::lock_serial_test_mutex();
    I18nOps::set_language("en");
    let mut harness = setup_harness();
    harness.step();

    let file_path = open_document_with_fixable_diagnostic(&mut harness);
    let line_number_rect = harness
        .query_all_by_label("1")
        .next()
        .expect("line number must be visible")
        .rect();
    let diagnostic_icon = harness
        .query_all_by_role(egui::accesskit::Role::Image)
        .find(|node| {
            let rect = node.rect();
            rect.center().x < line_number_rect.left()
                && (rect.center().y - line_number_rect.center().y).abs() < 8.0
        })
        .expect("diagnostic action icon must be visible");

    diagnostic_icon.hover();
    harness.run_steps(2);
    harness.get_by_label(&I18nOps::get().linter.fix).click();
    harness.run_steps(5);

    let state = harness.state_mut().app_state_mut();
    let active_path = state
        .active_document()
        .expect("lint fix review tab must be active")
        .path
        .to_string_lossy()
        .to_string();
    assert_eq!(active_path, "Katana://DiffReview/LintFixReview");
    let review = state
        .layout
        .diff_review_snapshot()
        .expect("lint fix review state must be created");
    assert_eq!(review.target_path, file_path.to_string_lossy());
    assert_eq!(review.after, "beta\n");
}

#[test]
fn lint_fix_review_tab_shows_cancel_all_button() {
    let _guard = crate::integration::lock_serial_test_mutex();
    I18nOps::set_language("en");
    let mut harness = setup_harness();
    harness.step();

    let restore_path = open_document_with_fixable_diagnostic(&mut harness);
    harness
        .state_mut()
        .trigger_action(AppAction::ApplyLintFixesForFiles(vec![
            lint_fix_batch(PathBuf::from("/tmp/first.md"), "alpha\n", "beta"),
            lint_fix_batch(PathBuf::from("/tmp/second.md"), "gamma\n", "delta"),
        ]));
    harness.run_steps(5);

    harness
        .get_by_label(&I18nOps::get().diff_review.reject_all)
        .click();
    harness.run_steps(5);

    let state = harness.state_mut().app_state_mut();
    assert!(state.layout.diff_review_snapshot().is_none());
    let active_path = state
        .active_document()
        .expect("original document must be restored")
        .path
        .clone();
    assert_eq!(active_path, restore_path);
}

#[test]
fn problems_fix_all_detected_opens_review_for_every_open_tab() {
    let _guard = crate::integration::lock_serial_test_mutex();
    I18nOps::set_language("en");
    let mut harness = setup_harness();
    harness.step();

    let paths = open_three_documents_with_fixable_diagnostics(&mut harness);
    harness
        .state_mut()
        .app_state_mut()
        .diagnostics
        .is_panel_open = true;
    harness.run_steps(3);

    harness
        .get_by_label(&I18nOps::get().status.fix_all_detected_problems)
        .click();
    harness.run_steps(5);

    let state = harness.state_mut().app_state_mut();
    let review = state
        .layout
        .diff_review_snapshot()
        .expect("lint fix review state must be created");
    assert_eq!(review.file_count, paths.len());
}

#[test]
fn problems_fix_all_keeps_unloaded_open_tab_in_review() {
    let _guard = crate::integration::lock_serial_test_mutex();
    I18nOps::set_language("en");
    let mut harness = setup_harness();
    harness.step();

    let paths = open_three_documents_with_fixable_diagnostics(&mut harness);
    let temp_dir = paths[0].parent().expect("fixture must have parent");
    let unloaded_path = temp_dir.join("unloaded.md");
    std::fs::write(&unloaded_path, "alpha\nsecond\n").expect("fixture must be written");
    let unloaded_path = unloaded_path
        .canonicalize()
        .expect("fixture path must be canonicalized");
    harness
        .state_mut()
        .app_state_mut()
        .document
        .open_documents
        .push(katana_core::document::Document::new_empty(&unloaded_path));
    harness
        .state_mut()
        .app_state_mut()
        .diagnostics
        .update_diagnostics_for_content(
            unloaded_path,
            "alpha\nsecond\n",
            vec![second_line_fixable_diagnostic()],
        );
    harness
        .state_mut()
        .app_state_mut()
        .diagnostics
        .is_panel_open = true;
    harness.run_steps(3);

    harness
        .get_by_label(&I18nOps::get().status.fix_all_detected_problems)
        .click();
    harness.run_steps(5);

    let state = harness.state_mut().app_state_mut();
    let review = state
        .layout
        .diff_review_snapshot()
        .expect("lint fix review state must be created");
    assert_eq!(review.file_count, paths.len() + 1);
}
