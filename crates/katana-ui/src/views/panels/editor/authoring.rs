use super::authoring_utils::AuthoringUtils;
use super::types::AuthoringTransform;
use crate::app_action::{CodeBlockKind, MarkdownAuthoringOp};

pub struct MarkdownAuthoringOps;

impl MarkdownAuthoringOps {
    /// Apply a `MarkdownAuthoringOp` to the buffer at the given selection range (byte offsets).
    ///
    /// When `sel_start == sel_end` the cursor is at a point; a snippet is inserted.
    /// When there is a selection, the selected text is wrapped / prefixed.
    ///
    /// Returns the transformed buffer and the resulting cursor byte range.
    pub fn apply(
        buffer: &str,
        sel_start: usize,
        sel_end: usize,
        op: MarkdownAuthoringOp,
    ) -> AuthoringTransform {
        /* WHY: Clamp to valid byte boundaries. */
        let (lo, hi, selected) = Self::selection(buffer, sel_start, sel_end);
        Self::apply_operation(buffer, lo, hi, selected, op)
    }

    fn selection(buffer: &str, sel_start: usize, sel_end: usize) -> (usize, usize, &str) {
        let lo = sel_start.min(sel_end).min(buffer.len());
        let hi = sel_start.max(sel_end).min(buffer.len());
        (lo, hi, &buffer[lo..hi])
    }

    fn apply_operation(
        buffer: &str,
        lo: usize,
        hi: usize,
        selected: &str,
        op: MarkdownAuthoringOp,
    ) -> AuthoringTransform {
        use MarkdownAuthoringOp as Op;
        let wrap = |marker| AuthoringUtils::wrap_inline(buffer, lo, hi, selected, marker, marker);
        let heading = |prefix| AuthoringUtils::prefix_line(buffer, lo, hi, selected, prefix);
        let prefix = |prefix| AuthoringUtils::prefix_each_line(buffer, lo, hi, selected, prefix);
        let insert = |snippet| AuthoringUtils::insert_snippet(buffer, lo, snippet);
        match op {
            Op::Bold => wrap("**"),
            Op::Italic => wrap("*"),
            Op::Strikethrough => wrap("~~"),
            Op::InlineCode => wrap("`"),
            Op::Heading1 => heading("# "),
            Op::Heading2 => heading("## "),
            Op::Heading3 => heading("### "),
            Op::BulletList => prefix("- "),
            Op::NumberedList => AuthoringUtils::prefix_each_line_numbered(buffer, lo, hi, selected),
            Op::Blockquote => prefix("> "),
            Op::CodeBlock(kind) => Self::apply_code_block(buffer, lo, hi, selected, kind),
            Op::HorizontalRule => insert("\n---\n"),
            Op::InsertLink if selected.is_empty() => insert("[link text](url)"),
            Op::InsertLink => AuthoringUtils::wrap_inline(buffer, lo, hi, selected, "[", "](url)"),
            Op::InsertTable => insert(
                "| Header 1 | Header 2 | Header 3 |\n| -------- | -------- | -------- |\n| Cell 1   | Cell 2   | Cell 3   |\n",
            ),
        }
    }

    fn apply_code_block(
        buffer: &str,
        lo: usize,
        hi: usize,
        selected: &str,
        kind: CodeBlockKind,
    ) -> AuthoringTransform {
        let open = format!("```{}\n", kind.info_string());
        AuthoringUtils::wrap_block(buffer, lo, hi, selected, &open, "\n```")
    }
}

#[cfg(test)]
include!("authoring_tests.rs");
