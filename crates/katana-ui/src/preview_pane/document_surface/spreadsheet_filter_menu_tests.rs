use super::*;
fn open_candidates(
    harness: &mut Harness<'static>,
    state: &SharedFilterState,
    commands: &SharedFilterCommands,
    open_label: &str,
    truncated: bool,
) {
    const REQUEST_LIMIT: usize = 512;
    harness.get_by_label(open_label).click();
    harness.run();
    assert!(matches!(
        take_commands(commands).as_slice(),
        [SpreadsheetFilterCommand::Candidates {
            sheet_index: TEST_SHEET,
            column: TEST_COLUMN,
            limit: REQUEST_LIMIT,
        }]
    ));
    deliver_candidates(state, truncated);
    harness.run();
}
fn assert_clear(commands: &SharedFilterCommands) {
    assert_eq!(
        take_commands(commands).as_slice(),
        [SpreadsheetFilterCommand::Clear {
            sheet_index: TEST_SHEET,
            column: Some(TEST_COLUMN),
        }]
    );
}
#[test]
fn real_menu_apply_dispatches_selected_values_and_clear_dispatches_clear() {
    let (mut harness, state, commands) = run_filter_harness(populated_filter_state(false));
    let (open_label, apply_label, clear_label) = menu_labels();
    open_candidates(&mut harness, &state, &commands, &open_label, false);
    harness.get_by_label(&apply_label).click();
    harness.run();
    assert_eq!(
        take_commands(&commands).as_slice(),
        [SpreadsheetFilterCommand::ApplyValues {
            sheet_index: TEST_SHEET,
            column: TEST_COLUMN,
            values: vec!["North".to_owned(), String::new()],
        }]
    );

    open_candidates(&mut harness, &state, &commands, &open_label, false);
    click_clear(&mut harness, &state, &commands, &clear_label);
    harness.run();
    assert_clear(&commands);
}
#[test]
fn real_menu_disables_apply_but_keeps_clear_for_truncated_candidates() {
    let (mut harness, state, commands) = run_filter_harness(populated_filter_state(true));
    let (open_label, apply_label, clear_label) = menu_labels();
    open_candidates(&mut harness, &state, &commands, &open_label, true);
    let apply = harness.get_by_label(&apply_label);
    for control in [&apply, &harness.get_by_label(&clear_label)] {
        let bounds = control
            .accesskit_node()
            .raw_bounds()
            .expect("control bounds");
        assert!(bounds.y0 >= 0.0 && bounds.y1 <= f64::from(TEST_VIEWPORT.y));
        assert!(bounds.x0 >= 0.0 && bounds.x1 <= f64::from(TEST_VIEWPORT.x));
    }
    apply.click();
    harness.run();
    assert!(take_commands(&commands).is_empty());

    click_clear(&mut harness, &state, &commands, &clear_label);
    harness.run();
    assert_clear(&commands);
}
#[test]
fn real_menu_select_all_keeps_the_menu_open_until_apply() {
    let (mut harness, state, commands) = run_filter_harness(populated_filter_state(false));
    let (open_label, apply_label, _) = menu_labels();
    let select_all = crate::i18n::I18nOps::get()
        .preview
        .spreadsheet_filter
        .select_all
        .clone();
    harness.get_by_label(&open_label).click();
    harness.run();
    assert!(matches!(
        take_commands(&commands).as_slice(),
        [SpreadsheetFilterCommand::Candidates { .. }]
    ));
    deliver_candidates(&state, false);
    harness.run();
    harness.get_by_label(&select_all).click();
    harness.run();
    assert!(take_commands(&commands).is_empty());
    harness.get_by_label(&apply_label).click();
    harness.run();
    assert_eq!(
        take_commands(&commands),
        vec![SpreadsheetFilterCommand::ApplyValues {
            sheet_index: TEST_SHEET,
            column: TEST_COLUMN,
            values: vec!["North".to_owned(), "South".to_owned(), String::new()],
        }]
    );
}
