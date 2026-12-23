use super::browser_assertions::async_assert_deadline;
use super::browser_frames::document_failure_advanced;
use super::frame_progress::document_frame_identity;
use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn wait_for_document_frame(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    previous_frame: Option<DocumentFrameIdentity>,
    previous_failure: Option<String>,
    timeout_seconds: f64,
) -> Result<(Duration, DocumentFrameIdentity)> {
    let started_at = Instant::now();
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        let failure = harness.state_mut().document_failure_for_test();
        if document_failure_advanced(previous_failure.as_deref(), failure.as_deref()) {
            let failure = failure.expect("advanced document failure must exist");
            bail!("document viewer failed before its first frame:\n{failure}");
        }
        let current = document_frame_identity(harness);
        let idle = harness.state_mut().document_is_idle_for_test() == Some(true);
        if idle && current.as_ref() != previous_frame.as_ref() {
            if let Some(current) = current {
                let elapsed = started_at.elapsed();
                println!(
                    "  document first frame ready in {:.3}s: format={}, item={}/{}, node={}",
                    elapsed.as_secs_f64(),
                    current.format,
                    current.active_index.saturating_add(1),
                    current.item_count,
                    current.node_kind,
                );
                return Ok((elapsed, current));
            }
        }
        if Instant::now() >= deadline {
            bail!("document viewer did not produce an initial frame within {timeout_seconds:.2}s");
        }
        sleep_frame(60.0);
    }
}

pub(super) fn wait_for_document_failure(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    previous: Option<&str>,
    expected: &str,
    timeout_seconds: f64,
) -> Result<()> {
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        if let Some(failure) = harness.state_mut().document_failure_for_test() {
            if previous != Some(failure.as_str()) {
                ensure!(
                    failure.contains(expected),
                    "document failure did not contain {expected:?}: {failure}"
                );
                println!("  document produced expected failure: {failure}");
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            bail!("document did not fail within {timeout_seconds:.2}s");
        }
        sleep_frame(60.0);
    }
}

pub(super) fn assert_document_frame(
    expected_format: Option<&str>,
    expected_item_count: Option<usize>,
    expected_node_kind: Option<&str>,
    frame: &DocumentFrameIdentity,
) -> Result<()> {
    if let Some(expected) = expected_format {
        ensure!(
            frame.format == expected,
            "document format mismatch: expected {expected:?}, got {:?}",
            frame.format
        );
    }
    if let Some(expected) = expected_item_count {
        ensure!(
            frame.item_count == expected,
            "document item count mismatch: expected {expected}, got {}",
            frame.item_count
        );
    }
    if let Some(expected) = expected_node_kind {
        ensure!(
            frame.node_kind == expected,
            "document node kind mismatch: expected {expected:?}, got {:?}",
            frame.node_kind
        );
    }
    Ok(())
}

pub(super) fn wait_for_document_surface_idle(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    timeout_seconds: f64,
    operation: &str,
) -> Result<()> {
    if document_frame_identity(harness).is_none() {
        return Ok(());
    }
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        if harness.state_mut().document_failure_for_test().is_some()
            || harness.state_mut().document_is_idle_for_test() == Some(true)
        {
            return Ok(());
        }
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        if Instant::now() >= deadline {
            let frame = document_frame_identity(harness);
            let idle = harness.state_mut().document_is_idle_for_test();
            let failure = harness.state_mut().document_failure_for_test();
            bail!(
                "document surface did not settle before {operation} within \
                 {timeout_seconds:.2}s: frame={frame:?}, idle={idle:?}, failure={failure:?}"
            );
        }
        sleep_frame(60.0);
    }
}
