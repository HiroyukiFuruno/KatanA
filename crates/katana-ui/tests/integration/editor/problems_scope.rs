use super::*;

#[test]
fn problems_status_count_follows_scope_only_while_panel_open() {
    let _guard = crate::integration::lock_serial_test_mutex();
    I18nOps::set_language("en");
    let mut harness = setup_harness();
    harness.step();

    open_three_documents_with_fixable_diagnostics(&mut harness);
    harness
        .state_mut()
        .app_state_mut()
        .diagnostics
        .is_panel_open = true;
    harness.run_steps(3);

    wait_for_label(&mut harness, &problem_count_label(3));
    harness.state_mut().app_state_mut().diagnostics.scope = ProblemsScope::ActiveTab;
    wait_for_label(&mut harness, &problem_count_label(1));

    let close_label = I18nOps::get().status.problems_panel_close.clone();
    wait_for_label(&mut harness, &close_label);
    harness.get_by_label(&close_label).click();
    wait_for_label(&mut harness, &problem_count_label(3));
}
