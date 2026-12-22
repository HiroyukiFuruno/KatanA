use super::browser_assertions::async_assert_deadline;
use super::runtime_metrics::current_office_worker_count;
use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn close_all_documents_and_wait_for_idle(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    timeout_seconds: f64,
) -> Result<()> {
    let deadline = async_assert_deadline(timeout_seconds)?;
    println!("  closing all documents: count={}", document_count(harness));
    close_extra_documents(harness, recording.as_deref_mut(), deadline)?;
    close_active_document_and_wait_for_idle(
        harness,
        recording,
        deadline
            .saturating_duration_since(Instant::now())
            .as_secs_f64(),
        "close_all_documents",
    )
}

fn close_extra_documents(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    deadline: Instant,
) -> Result<()> {
    while document_count(harness) > 1 {
        let active_index = harness
            .state_mut()
            .app_state_for_test()
            .document
            .active_doc_idx
            .context("close_all_documents requires an active document")?;
        harness
            .state_mut()
            .trigger_action(AppAction::ForceCloseDocument(active_index));
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        ensure!(
            Instant::now() < deadline,
            "close_all_documents exceeded its shared close budget"
        );
    }
    Ok(())
}

fn document_count(harness: &mut Harness<'_, KatanaApp>) -> usize {
    harness
        .state_mut()
        .app_state_for_test()
        .document
        .open_documents
        .len()
}

pub(super) fn close_active_document_and_wait_for_idle(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    timeout_seconds: f64,
    operation: &str,
) -> Result<()> {
    let active_index = harness
        .state_mut()
        .app_state_for_test()
        .document
        .active_doc_idx
        .with_context(|| format!("{operation} requires an active document"))?;
    harness
        .state_mut()
        .trigger_action(AppAction::ForceCloseDocument(active_index));
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        let open_documents = harness
            .state_mut()
            .app_state_for_test()
            .document
            .open_documents
            .len();
        let resources = harness.state_mut().preview_resource_counts_for_test();
        let (document_workers, kdv_resources) =
            harness.state_mut().document_lifecycle_resources_for_test();
        let office_workers = current_office_worker_count()?;
        if open_documents == 0
            && resources == (0, 0, 0, 0, 0, 0)
            && office_workers == 0
            && document_workers == 0
            && kdv_resources == Default::default()
        {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "{operation} did not release resources within {timeout_seconds:.2}s: open_documents={open_documents}, resources={resources:?}, office_workers={office_workers}, document_workers={document_workers}, kdv_resources={kdv_resources:?}"
            );
        }
        sleep_frame(60.0);
    }
}
