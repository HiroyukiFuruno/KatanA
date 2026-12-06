use super::types::AuthoringTransform;

pub struct AuthoringUtils;

impl AuthoringUtils {
    /// Wrap the current selection (or insert markers at cursor) with `prefix` … `suffix`.
    pub fn wrap_inline(
        buffer: &str,
        lo: usize,
        hi: usize,
        selected: &str,
        prefix: &str,
        suffix: &str,
    ) -> AuthoringTransform {
        let before = &buffer[..lo];
        let after = &buffer[hi..];
        let inner = if selected.is_empty() {
            "text".to_string()
        } else {
            selected.to_string()
        };
        let inserted = format!("{prefix}{inner}{suffix}");
        let new_cursor_start = before.len() + prefix.len();
        let new_cursor_end = new_cursor_start + inner.len();
        AuthoringTransform {
            buffer: format!("{before}{inserted}{after}"),
            cursor_start: new_cursor_start,
            cursor_end: new_cursor_end,
        }
    }

    /// Prefix the current line (determined by the cursor position) with `prefix`.
    pub fn prefix_line(
        buffer: &str,
        lo: usize,
        _hi: usize,
        _selected: &str,
        prefix: &str,
    ) -> AuthoringTransform {
        /* WHY: Find the start of the line that contains `lo`. */
        let line_start = buffer[..lo].rfind('\n').map(|n| n + 1).unwrap_or(0);
        let before = &buffer[..line_start];
        let after = &buffer[line_start..];
        let new_offset = line_start + prefix.len() + (lo - line_start);
        AuthoringTransform {
            buffer: format!("{before}{prefix}{after}"),
            cursor_start: new_offset,
            cursor_end: new_offset,
        }
    }

    /// Prefix every line in the selection with `prefix`.
    pub fn prefix_each_line(
        buffer: &str,
        lo: usize,
        hi: usize,
        selected: &str,
        prefix: &str,
    ) -> AuthoringTransform {
        Self::prefix_lines(buffer, lo, hi, selected, |_| prefix.to_string())
    }

    /// Prefix each line in selection with an incrementing number ("1. ", "2. ", …).
    pub fn prefix_each_line_numbered(
        buffer: &str,
        lo: usize,
        hi: usize,
        selected: &str,
    ) -> AuthoringTransform {
        Self::prefix_lines(buffer, lo, hi, selected, |index| format!("{}. ", index + 1))
    }

    fn prefix_lines(
        buffer: &str,
        lo: usize,
        hi: usize,
        selected: &str,
        prefix: impl Fn(usize) -> String,
    ) -> AuthoringTransform {
        let (line_start, region) = Self::prefix_region(buffer, lo, hi, selected);

        /* WHY: 空行でも prefix を挿入し、cursor が範囲外にならないようにする。 */
        let prefixed = if region.is_empty() {
            prefix(0)
        } else {
            region
                .lines()
                .enumerate()
                .map(|(i, line)| format!("{}{line}", prefix(i)))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let before = &buffer[..line_start];
        let after = &buffer[line_start + region.len()..];
        AuthoringTransform {
            buffer: format!("{before}{prefixed}{after}"),
            cursor_start: before.len() + prefix(0).len(),
            cursor_end: before.len() + prefixed.len(),
        }
    }

    fn prefix_region<'a>(
        buffer: &'a str,
        lo: usize,
        hi: usize,
        selected: &str,
    ) -> (usize, &'a str) {
        let line_start = buffer[..lo].rfind('\n').map(|n| n + 1).unwrap_or(0);
        let region = if selected.is_empty() {
            let line_end = buffer[lo..]
                .find('\n')
                .map(|n| lo + n)
                .unwrap_or(buffer.len());
            &buffer[line_start..line_end]
        } else {
            &buffer[line_start..hi.min(buffer.len())]
        };

        (line_start, region)
    }

    /// Wrap the selection (or insert a placeholder) between `open` and `close` block markers.
    pub fn wrap_block(
        buffer: &str,
        lo: usize,
        hi: usize,
        selected: &str,
        open: &str,
        close: &str,
    ) -> AuthoringTransform {
        let before = &buffer[..lo];
        let after = &buffer[hi..];
        let inner = if selected.is_empty() {
            "code here".to_string()
        } else {
            selected.to_string()
        };
        let inserted = format!("{open}{inner}{close}");
        /* WHY: Position cursor just after the opening fence so user types code. */
        let new_cursor_start = before.len() + open.len();
        let new_cursor_end = new_cursor_start + inner.len();
        AuthoringTransform {
            buffer: format!("{before}{inserted}{after}"),
            cursor_start: new_cursor_start,
            cursor_end: new_cursor_end,
        }
    }

    /// Insert a literal snippet at the cursor position (no selection used).
    pub fn insert_snippet(buffer: &str, lo: usize, snippet: &str) -> AuthoringTransform {
        let before = &buffer[..lo];
        let after = &buffer[lo..];
        let new_cursor = before.len() + snippet.len();
        AuthoringTransform {
            buffer: format!("{before}{snippet}{after}"),
            cursor_start: new_cursor,
            cursor_end: new_cursor,
        }
    }
}
