use super::*;

#[test]
fn frame_uses_measured_column_pitch() {
    let original = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(500.0, 20.0));
    let mut rect = original;
    TableLayoutCalculator::align_frame_to_columns(
        &mut rect,
        &[86.0, 86.0, 86.0],
        &[110.0, 210.0],
        14.0,
    );
    assert_eq!((rect.min.x, rect.max.x), (10.0, 310.0));
    let mut rect = original;
    TableLayoutCalculator::align_frame_to_columns(&mut rect, &[86.0, 86.0], &[110.0], 14.0);
    assert_eq!((rect.min.x, rect.max.x), (10.0, 210.0));
    for (widths, boundaries) in [
        (&[86.0, 87.0][..], &[110.0][..]),
        (&[86.0][..], &[][..]),
        (&[86.0, 86.0][..], &[][..]),
    ] {
        let mut rect = original;
        TableLayoutCalculator::align_frame_to_columns(&mut rect, widths, boundaries, 14.0);
        assert_eq!(rect, original);
    }
}

#[test]
fn test_compute_alloc_widths_even_split() {
    let num_cols = 3;
    let available_w = 300.0;
    let ideal_w_and_index = vec![(100.0, 0), (100.0, 1), (100.0, 2)];
    let allocs =
        TableLayoutCalculator::compute_alloc_widths(num_cols, available_w, &ideal_w_and_index);
    /* WHY: All fit under fair_w (100 each), so each gets fair_w = 100. */
    assert_eq!(allocs, vec![100.0, 100.0, 100.0]);
}

#[test]
fn test_compute_alloc_widths_all_fit_uniform() {
    /* WHY: When all columns fit, they should ALL get fair_w regardless of individual ideal_w,
     * so compact tables keep a uniform column balance. */
    let num_cols = 3;
    let available_w = 600.0;
    let ideal_w_and_index = vec![(50.0, 0), (80.0, 1), (100.0, 2)];
    let allocs =
        TableLayoutCalculator::compute_alloc_widths(num_cols, available_w, &ideal_w_and_index);
    assert_eq!(allocs, vec![200.0, 200.0, 200.0]);
}

#[test]
fn test_compute_alloc_widths_uneven_fit() {
    let num_cols = 3;
    let available_w = 300.0;
    /* WHY: Col 0 (ideal=50) fits under fair_share. Cols 1,2 (ideal=150) exceed it.
     * Col 0 gets 50, remaining 250 / 2 = 125 each. */
    let ideal_w_and_index = vec![(50.0, 0), (150.0, 1), (150.0, 2)];
    let allocs =
        TableLayoutCalculator::compute_alloc_widths(num_cols, available_w, &ideal_w_and_index);
    assert_eq!(allocs, vec![50.0, 125.0, 125.0]);
}

#[test]
fn test_compute_alloc_widths_all_constrained() {
    let num_cols = 2;
    let available_w = 100.0;
    let ideal_w_and_index = vec![(200.0, 0), (200.0, 1)];
    let allocs =
        TableLayoutCalculator::compute_alloc_widths(num_cols, available_w, &ideal_w_and_index);
    /* WHY: Both exceed fair_w, so greedy path. Each gets 50.0 (fair_share). */
    assert_eq!(allocs, vec![50.0, 50.0]);
}

#[test]
fn test_compute_alloc_widths_short_long_short() {
    /* WHY: Reproduces mixed short+long columns where short columns must remain visible. */
    let num_cols = 3;
    let available_w = 500.0;
    let ideal_w_and_index = vec![(46.0, 0), (46.0, 2), (1576.0, 1)];
    let allocs =
        TableLayoutCalculator::compute_alloc_widths(num_cols, available_w, &ideal_w_and_index);
    assert!(
        allocs[0] >= 46.0,
        "Short col 0 should get at least its ideal width"
    );
    assert!(
        allocs[2] >= 46.0,
        "Short col 2 should get at least its ideal width"
    );
    assert!(
        allocs[1] >= GUARANTEED_MIN_WIDTH,
        "Long col 1 should get at least GUARANTEED_MIN_WIDTH"
    );
    let total: f32 = allocs.iter().sum();
    assert!(
        (total - available_w).abs() < 1.0,
        "Total allocation should approximately equal available_w"
    );
}

#[test]
fn test_calculate_col_max_chars() {
    use pulldown_cmark::Event;
    let table_data = Table {
        header: vec![vec![(0, (Event::Text("Header".into()), 0..6))]],
        rows: vec![vec![vec![(1, (Event::Text("LongerText".into()), 0..10))]]],
    };
    let chars = TableLayoutCalculator::calculate_col_max_chars(&table_data, 1);
    assert_eq!(chars[0], 10);
}

#[test]
fn test_compute_ideal_widths() {
    let chars = vec![5, 10, 3];
    let result = TableLayoutCalculator::compute_ideal_widths(&chars, 6.0, 16.0);
    assert_eq!(result.len(), 3);
    assert_eq!(result[0].1, 2);
    assert!((result[0].0 - 34.0).abs() < 0.1);
    assert_eq!(result[1].1, 0);
    assert!((result[1].0 - 46.0).abs() < 0.1);
    assert_eq!(result[2].1, 1);
    assert!((result[2].0 - 76.0).abs() < 0.1);
}
