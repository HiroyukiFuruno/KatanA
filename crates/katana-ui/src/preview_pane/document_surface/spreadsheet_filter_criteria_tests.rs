use super::*;
#[test]
fn metadata_projects_values_and_special_criteria() {
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(
        Some(metadata(
            0,
            vec![
                SpreadsheetFilterCriterion::Values(vec!["North".into()]),
                SpreadsheetFilterCriterion::Blank,
                SpreadsheetFilterCriterion::NonBlank,
            ],
        )),
        None,
    );
    state.request(0, 1);
    assert!(state.selected_values.contains("North"));
    assert!(state.include_blank);
    assert!(state.include_non_blank);
}

#[test]
fn non_blank_criterion_selects_nonempty_candidates_without_empty_value() {
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(
        Some(metadata(0, vec![SpreadsheetFilterCriterion::NonBlank])),
        None,
    );
    state.request(0, 1);
    state.update_metadata(
        Some(metadata(0, vec![SpreadsheetFilterCriterion::NonBlank])),
        Some(&SpreadsheetFilterEvent::Candidates {
            sheet_index: 0,
            column: 1,
            values: vec![String::new(), "North".into(), "South".into()],
            truncated: false,
        }),
    );
    assert_eq!(
        selected_filter_values(&state),
        vec!["North".to_owned(), "South".to_owned()]
    );
    assert!(!state.include_blank);
}

#[test]
fn stale_candidate_event_is_ignored_after_sheet_change() {
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(Some(metadata(0, Vec::new())), None);
    state.request(0, 1);
    state.update_metadata(Some(metadata(1, Vec::new())), None);
    state.update_metadata(
        Some(metadata(1, Vec::new())),
        Some(&SpreadsheetFilterEvent::Candidates {
            sheet_index: 0,
            column: 1,
            values: vec!["stale".into()],
            truncated: false,
        }),
    );
    assert!(state.requested.is_none());
    assert!(state.candidate_values.is_empty());
}

#[test]
fn unfiltered_candidate_response_selects_all_values() {
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(Some(metadata(0, Vec::new())), None);
    state.request(0, 1);
    state.update_metadata(
        Some(metadata(0, Vec::new())),
        Some(&SpreadsheetFilterEvent::Candidates {
            sheet_index: 0,
            column: 1,
            values: vec!["North".into(), "South".into()],
            truncated: false,
        }),
    );
    assert_eq!(
        state.selected_values,
        ["North".to_owned(), "South".to_owned()]
            .into_iter()
            .collect()
    );
    assert!(!state.candidate_truncated);
}

#[test]
fn blank_candidate_is_projected_to_blank_checkbox_once() {
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(Some(metadata(0, Vec::new())), None);
    state.request(0, 1);
    state.update_metadata(
        Some(metadata(0, Vec::new())),
        Some(&SpreadsheetFilterEvent::Candidates {
            sheet_index: 0,
            column: 1,
            values: vec![String::new(), "North".into()],
            truncated: false,
        }),
    );
    assert!(state.include_blank);
    assert_eq!(state.candidate_values, vec!["North".to_owned()]);
    assert_eq!(
        selected_filter_values(&state),
        vec!["North".to_owned(), String::new()]
    );
}

#[test]
fn clearing_blank_checkbox_excludes_empty_apply_value() {
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(
        Some(metadata(0, vec![SpreadsheetFilterCriterion::Blank])),
        None,
    );
    state.request(0, 1);
    state.include_blank = false;
    assert!(selected_filter_values(&state).is_empty());
}

#[test]
fn blank_criterion_projects_to_empty_apply_value() {
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(
        Some(metadata(0, vec![SpreadsheetFilterCriterion::Blank])),
        None,
    );
    state.request(0, 1);
    assert_eq!(selected_filter_values(&state), vec![String::new()]);
}

#[test]
fn truncated_candidate_response_is_retained_as_unsafe_to_apply() {
    let mut state = SpreadsheetFilterUiState::default();
    state.update_metadata(Some(metadata(0, Vec::new())), None);
    state.request(0, 1);
    state.update_metadata(
        Some(metadata(0, Vec::new())),
        Some(&SpreadsheetFilterEvent::Candidates {
            sheet_index: 0,
            column: 1,
            values: vec!["North".into()],
            truncated: true,
        }),
    );
    assert!(state.candidate_truncated);
}
