use egui::Ui;
use egui_commonmark::Table;

const MIN_FRACTION: usize = 1;
/* WHY: Every column must get at least this many pixels regardless of available space,
 * to prevent short/narrow columns from collapsing to zero when a wide column dominates. */
const GUARANTEED_MIN_WIDTH: f32 = 40.0;
/* WHY: 列の水平間隔を upstream と一致させる。 */
pub(crate) const ITEM_SPACING: f32 = 14.0;
const CHAR_WIDTH_MUL: f32 = 6.0;
const BASE_WIDTH_OFFSET: f32 = 16.0;
const TABLE_WIDTH_PADDING: f32 = 22.0;

pub(crate) struct TableLayout {
    pub(crate) columns: usize,
    pub(crate) available_width: f32,
    pub(crate) table_width: f32,
    pub(crate) column_widths: Vec<f32>,
}

pub(crate) struct TableLayoutCalculator;

impl TableLayoutCalculator {
    pub(crate) fn calculate(ui: &Ui, table: &Table<'_>, max_width: f32) -> TableLayout {
        let columns = table.header.len().max(1);
        /* WHY: 分割表示の幅は親の max_rect に制限される場合がある。 */
        let available_width = ui.available_width().min(max_width);
        let chars = Self::calculate_col_max_chars(table, columns);
        let ideal = Self::compute_ideal_widths(&chars, CHAR_WIDTH_MUL, BASE_WIDTH_OFFSET);
        /* WHY: 枠と内容がはみ出さないよう upstream の幅計算に合わせる。 */
        let table_width = (available_width - TABLE_WIDTH_PADDING).max(0.0);
        /* WHY: Grid は間隔を一つ余分に使うため、列数分を差し引く。 */
        let budget =
            (available_width - TABLE_WIDTH_PADDING - columns as f32 * ITEM_SPACING).max(0.0);
        let column_widths = Self::compute_alloc_widths(columns, budget, &ideal);
        TableLayout {
            columns,
            available_width,
            table_width,
            column_widths,
        }
    }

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
            Self::allocate_by_width(available_w, ideal_w_and_index, &mut col_alloc_width);
        }
        col_alloc_width
    }
    fn allocate_by_width(
        available_w: f32,
        ideal_w_and_index: &[(f32, usize)],
        col_alloc_width: &mut [f32],
    ) {
        /* WHY: Not all fit → allocate greedily, smallest first (pulldown.rs reference). */
        let mut remaining_w = available_w;
        let mut remaining_cols = col_alloc_width.len();

        for &(ideal_w, col_idx) in ideal_w_and_index {
            let fair_share = remaining_w / (remaining_cols as f32);

            let alloc_w = if ideal_w < fair_share {
                ideal_w
            } else {
                /* WHY: Cap at fair_share but guarantee at least GUARANTEED_MIN_WIDTH
                 * so narrow columns next to a dominating column stay visible. */
                let reserved_for_others =
                    GUARANTEED_MIN_WIDTH * (remaining_cols.saturating_sub(1)) as f32;
                let max_for_current = (remaining_w - reserved_for_others).max(GUARANTEED_MIN_WIDTH);
                fair_share.min(max_for_current)
            };

            col_alloc_width[col_idx] = alloc_w;
            remaining_w -= alloc_w;
            remaining_cols -= MIN_FRACTION;
        }
    }
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
