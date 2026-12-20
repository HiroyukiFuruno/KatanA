use super::*;
#[test]
fn compact_inline_rows_short_and_long_runs() {
    use super::super::DiffCompactionOps;

    /* WHY: short run (no collapse) */
    let short_lines = vec![
        DiffLine::unchanged(1, 1, "1"),
        DiffLine::removed(2, "2"),
        DiffLine::added(2, "2b"),
        DiffLine::unchanged(3, 3, "3"),
    ];
    let compacted_short = DiffCompactionOps::compact_inline_rows(&short_lines);
    assert!(!compacted_short.is_empty());

    /* WHY: long run (should collapse) */
    let mut long_lines = Vec::new();
    for i in 1..15 {
        long_lines.push(DiffLine::unchanged(i, i, &format!("{}", i)));
    }
    let compacted_long = DiffCompactionOps::compact_inline_rows(&long_lines);
    assert!(
        compacted_long
            .iter()
            .any(|r| matches!(r, InlineDiffRow::Collapsed(_)))
    );
}

#[test]
fn compact_inline_rows_all_unchanged_short_run() {
    use super::super::DiffCompactionOps;

    let mut lines = Vec::new();
    for i in 1..=3 {
        lines.push(DiffLine::unchanged(i, i, &format!("{}", i)));
    }
    let compacted = DiffCompactionOps::compact_inline_rows(&lines);
    assert_eq!(compacted.len(), 1);
    let InlineDiffRow::Collapsed(block) = &compacted[0] else {
        panic!("expected collapsed block");
    };
    assert_eq!(block.line_count, 3);
    assert_eq!(block.lines, lines);
}

#[test]
fn build_handles_trailing_removed_lines() {
    let model = DiffModelOps::build("a\nb\nc\nd\n", "a\nb\n");
    assert!(
        model
            .inline_rows
            .iter()
            .any(|r| matches!(r, InlineDiffRow::Line(l) if l.kind == DiffLineKind::Removed))
    );
}

#[test]
fn compact_inline_rows_middle_long_run_keeps_context() {
    use super::super::DiffCompactionOps;

    let mut lines = Vec::new();
    lines.push(DiffLine::removed(1, "pre-change"));
    for i in 0..11 {
        lines.push(DiffLine::unchanged(2 + i, 2 + i, &format!("L{}", i + 1)));
    }
    lines.push(DiffLine::added(200, "post-change"));

    let compacted = DiffCompactionOps::compact_inline_rows(&lines);

    /* WHY: leading changed line preserved */
    assert!(
        matches!(compacted.first().unwrap(), InlineDiffRow::Line(l) if l.kind == DiffLineKind::Removed)
    );

    let collapsed_idx = compacted
        .iter()
        .position(|r| matches!(r, InlineDiffRow::Collapsed(_)))
        .expect("expected a collapsed block");

    assert_eq!(compacted.len(), 3);
    assert_eq!(collapsed_idx, 1);

    /* WHY: trailing changed line preserved */
    assert!(
        matches!(compacted.last().unwrap(), InlineDiffRow::Line(l) if l.kind == DiffLineKind::Added)
    );
}
