use egui_commonmark::Table;

const MIN_FRACTION: usize = 1;
/* WHY: Every column must get at least this many pixels regardless of available space,
 * to prevent short/narrow columns from collapsing to zero when a wide column dominates. */
const GUARANTEED_MIN_WIDTH: f32 = 40.0;

pub(crate) struct TableLayoutCalculator;

impl TableLayoutCalculator {
    pub(crate) fn has_uniform_widths(widths: &[f32]) -> bool {
        widths
            .windows(2)
            .all(|pair| (pair[0] - pair[1]).abs() < f32::EPSILON)
    }

    /* WHY: 描画済みセルの位置に枠を合わせ、余白による境界線のずれを防ぐ。 */
    pub(crate) fn align_frame_to_columns(
        rect: &mut egui::Rect,
        widths: &[f32],
        boundaries: &[f32],
        spacing: f32,
    ) {
        if widths.len() <= 1
            || boundaries.len() != widths.len() - 1
            || !Self::has_uniform_widths(widths)
        {
            return;
        }
        let first = boundaries[0];
        let interval = boundaries
            .get(1)
            .map(|boundary| *boundary - first)
            .unwrap_or(widths[0] + spacing);
        if interval > 0.0 {
            rect.min.x = first - interval;
            rect.max.x = boundaries[boundaries.len() - 1] + interval;
        }
    }

    /* WHY: 横スクロール時だけ表示範囲に収め、通常時は枠の実座標を保つ。 */
    pub(crate) fn clip_overflow(rect: &mut egui::Rect, visible: egui::Rect) {
        if rect.width() > visible.width() {
            *rect = egui::Rect::from_min_size(rect.min, egui::vec2(visible.width(), rect.height()));
        }
    }

    /* WHY: Counts the maximum character width needed for each column by scanning
     * header + body spans. Matches pulldown.rs reference (line 1690-1704). */
    pub(crate) fn calculate_col_max_chars(table_data: &Table<'_>, num_cols: usize) -> Vec<usize> {
        let mut col_max_chars = vec![0usize; num_cols];
        for (col, max_chars) in col_max_chars.iter_mut().enumerate() {
            let mut current_max = 0;
            if let Some(header_col) = table_data.header.get(col) {
                let chars: usize = header_col.iter().map(|x| (x.1).1.len()).sum();
                current_max = current_max.max(chars);
            }
            for row in table_data.rows.iter() {
                if let Some(col_data) = row.get(col) {
                    let chars: usize = col_data.iter().map(|x| (x.1).1.len()).sum();
                    current_max = current_max.max(chars);
                }
            }
            *max_chars = current_max;
        }
        col_max_chars
    }

    /* WHY: Computes ideal_w = (chars * char_width_mul) + base_offset for each column,
     * sorted ascending. Matches pulldown.rs reference (line 1710-1716). */
    pub(crate) fn compute_ideal_widths(
        col_max_chars: &[usize],
        char_width_mul: f32,
        base_offset: f32,
    ) -> Vec<(f32, usize)> {
        let mut result: Vec<(f32, usize)> = col_max_chars
            .iter()
            .enumerate()
            .map(|(i, &len)| ((len as f32 * char_width_mul) + base_offset, i))
            .collect();
        result.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        result
    }

    /* WHY: Allocates column widths. Matches pulldown.rs reference EXACTLY (line 1718-1739).
     *
     * Strategy:
     * 1. If ALL columns fit within fair_w (= available_w / num_cols), give every column fair_w.
     *    This keeps column widths visually uniform when content is short.
     * 2. Otherwise, process columns smallest-first:
     *    - If ideal_w < fair_share of remaining budget → use ideal_w
     *    - Otherwise → cap at fair_share
     *    This gives small columns their natural width and splits the rest evenly among big ones.
     *
     * Additionally, GUARANTEED_MIN_WIDTH prevents a column from collapsing to zero when a
     * single column's ideal_w dominates the available space. */
    pub(crate) fn compute_alloc_widths(
        num_cols: usize,
        available_w: f32,
        ideal_w_and_index: &[(f32, usize)],
    ) -> Vec<f32> {
        let mut col_alloc_width = vec![0.0; num_cols];

        /* WHY: When every ideal width fits inside fair share, force strict uniform widths.
         * This avoids narrow-column drift in compact tables. */
        let fair_w = available_w / num_cols as f32;
        let all_fit = ideal_w_and_index.iter().all(|(w, _)| *w <= fair_w);
        if all_fit {
            for &(_, col_idx) in ideal_w_and_index {
                col_alloc_width[col_idx] = fair_w;
            }
        } else {
            /* WHY: Not all fit → allocate greedily, smallest first (pulldown.rs reference). */
            let mut remaining_w = available_w;
            let mut remaining_cols = num_cols;

            for &(ideal_w, col_idx) in ideal_w_and_index {
                let fair_share = remaining_w / (remaining_cols as f32);

                let alloc_w = if ideal_w < fair_share {
                    ideal_w
                } else {
                    /* WHY: Cap at fair_share but guarantee at least GUARANTEED_MIN_WIDTH
                     * so narrow columns next to a dominating column stay visible. */
                    let reserved_for_others =
                        GUARANTEED_MIN_WIDTH * (remaining_cols.saturating_sub(1)) as f32;
                    let max_for_current =
                        (remaining_w - reserved_for_others).max(GUARANTEED_MIN_WIDTH);
                    fair_share.min(max_for_current)
                };

                col_alloc_width[col_idx] = alloc_w;
                remaining_w -= alloc_w;
                remaining_cols -= MIN_FRACTION;
            }
        }

        col_alloc_width
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_frame_is_clipped_but_narrow_frame_keeps_its_geometry() {
        let visible = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 200.0));
        let mut narrow = egui::Rect::from_min_size(egui::pos2(5.0, 10.0), egui::vec2(80.0, 30.0));
        let original = narrow;
        TableLayoutCalculator::clip_overflow(&mut narrow, visible);
        assert_eq!(narrow, original);
        let mut wide = egui::Rect::from_min_size(egui::pos2(5.0, 10.0), egui::vec2(150.0, 30.0));
        TableLayoutCalculator::clip_overflow(&mut wide, visible);
        assert_eq!(wide.min, egui::pos2(5.0, 10.0));
        assert_eq!(wide.size(), egui::vec2(100.0, 30.0));
    }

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
}
