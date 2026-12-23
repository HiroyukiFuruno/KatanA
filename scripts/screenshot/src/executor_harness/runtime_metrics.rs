use super::*;

pub(super) fn capture_runtime_snapshot(
    harness: &mut Harness<'_, KatanaApp>,
    observed: ObservedFrameProgress,
) -> Result<RuntimeSnapshot> {
    let (previews, html_surfaces, document_surfaces, frames, textures, cache_entries) =
        harness.state_mut().preview_resource_counts_for_test();
    let (document_workers, kdv_resources) =
        harness.state_mut().document_lifecycle_resources_for_test();
    Ok(RuntimeSnapshot {
        rss_kib: current_process_rss_kib()?,
        ui_frame: harness.ctx.cumulative_frame_nr(),
        observed,
        previews,
        html_surfaces,
        document_surfaces,
        office_workers: current_office_worker_count()?,
        document_workers,
        kdv_resources,
        frames,
        textures,
        cache_entries,
    })
}

pub(super) fn assert_runtime_snapshot(
    baseline: &RuntimeSnapshot,
    current: &RuntimeSnapshot,
    expected: &crate::request::AssertRuntimeSnapshotStep,
) -> Result<()> {
    let rss_delta_kib = current.rss_kib.saturating_sub(baseline.rss_kib);
    let ui_frame_delta = current.ui_frame.saturating_sub(baseline.ui_frame);
    let html_frame_delta = current.observed.html.saturating_sub(baseline.observed.html);
    let document_frame_delta = current
        .observed
        .document
        .saturating_sub(baseline.observed.document);
    ensure!(
        rss_delta_kib <= expected.max_rss_delta_kib,
        "RSS delta exceeded runtime budget: {rss_delta_kib} KiB > {} KiB; baseline={baseline:?}, current={current:?}",
        expected.max_rss_delta_kib
    );
    ensure!(
        ui_frame_delta >= expected.min_ui_frame_delta,
        "UI heartbeat did not make enough progress: {ui_frame_delta} < {}; baseline={baseline:?}, current={current:?}",
        expected.min_ui_frame_delta
    );
    ensure!(
        html_frame_delta >= expected.min_html_frames_observed,
        "HTML generation progress is incomplete: {html_frame_delta} < {}; baseline={baseline:?}, current={current:?}",
        expected.min_html_frames_observed
    );
    ensure!(
        document_frame_delta >= expected.min_document_frames_observed,
        "document generation progress is incomplete: {document_frame_delta} < {}; baseline={baseline:?}, current={current:?}",
        expected.min_document_frames_observed
    );
    if expected.max_document_surfaces == 0 {
        ensure!(
            current.document_workers == 0 && current.kdv_resources == Default::default(),
            "document lifecycle resources remain after preview removal: current={current:?}"
        );
    }
    ensure!(
        current.previews <= expected.max_previews
            && current.html_surfaces <= expected.max_html_surfaces
            && current.document_surfaces <= expected.max_document_surfaces
            && current.office_workers <= expected.max_office_workers
            && current.frames <= expected.max_frames
            && current.textures <= expected.max_textures
            && current.cache_entries <= expected.max_cache_entries,
        "preview resources did not return to the configured bound: current={current:?}, limits=(previews={}, html_surfaces={}, document_surfaces={}, office_workers={}, frames={}, textures={}, cache_entries={})",
        expected.max_previews,
        expected.max_html_surfaces,
        expected.max_document_surfaces,
        expected.max_office_workers,
        expected.max_frames,
        expected.max_textures,
        expected.max_cache_entries
    );
    Ok(())
}

#[cfg(unix)]
fn current_process_rss_kib() -> Result<u64> {
    let process_id = std::process::id().to_string();
    let mut command = ProcessService::create_command("ps");
    command.args(["-o", "rss=", "-p", process_id.as_str()]);
    let output =
        ProcessService::output(command).context("failed to sample screenshot-runner RSS")?;
    ensure!(output.status.success(), "ps failed while sampling RSS");
    String::from_utf8(output.stdout)
        .context("ps RSS output was not UTF-8")?
        .trim()
        .parse::<u64>()
        .context("ps RSS output was not an integer KiB value")
}

#[cfg(not(unix))]
fn current_process_rss_kib() -> Result<u64> {
    bail!("runtime RSS snapshots are currently supported on Unix targets")
}

#[cfg(unix)]
pub(super) fn current_office_worker_count() -> Result<usize> {
    let process_id = std::process::id();
    let mut command = ProcessService::create_command("ps");
    command.args(["-axo", "ppid=,comm="]);
    let output =
        ProcessService::output(command).context("failed to enumerate Office worker processes")?;
    ensure!(
        output.status.success(),
        "ps failed while enumerating Office workers"
    );
    let stdout = String::from_utf8(output.stdout).context("ps worker output was not UTF-8")?;
    Ok(stdout
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let parent = fields.next()?.parse::<u32>().ok()?;
            let command = fields.next()?;
            Some(parent == process_id && command.contains("kdv-office-worker"))
        })
        .filter(|matches| *matches)
        .count())
}

#[cfg(not(unix))]
pub(super) fn current_office_worker_count() -> Result<usize> {
    bail!("Office worker process snapshots are currently supported on Unix targets")
}
