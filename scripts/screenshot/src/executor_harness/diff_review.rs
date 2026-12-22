use super::*;

pub(super) fn assert_diff_review(
    harness: &mut Harness<'_, KatanaApp>,
    assertion: &AssertDiffReviewStep,
) -> Result<()> {
    harness.run_steps(120);
    let snapshot = harness
        .state_mut()
        .app_state_mut()
        .layout
        .diff_review_snapshot()
        .context("expected an active diff review, but no diff review is active")?;

    if let Some(expected_count) = assertion.file_count {
        if snapshot.file_count != expected_count {
            bail!(
                "diff review assertion failed: expected {expected_count} files, got {}",
                snapshot.file_count
            );
        }
    }

    if let Some(expected) = &assertion.target_path_contains {
        if !snapshot.target_path.contains(expected) {
            bail!(
                "diff review assertion failed: expected target path to contain {:?}, got {:?}",
                expected,
                snapshot.target_path
            );
        }
    }
    if let Some(expected) = &assertion.before_contains {
        if !snapshot.before.contains(expected) {
            bail!(
                "diff review assertion failed: expected before content to contain {:?}",
                expected
            );
        }
    }
    if let Some(expected) = &assertion.after_contains {
        if !snapshot.after.contains(expected) {
            bail!(
                "diff review assertion failed: expected after content to contain {:?}",
                expected
            );
        }
    }

    println!("  diff review matched: {}", snapshot.target_path);
    Ok(())
}
