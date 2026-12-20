mod fixtures;
mod png_explorer;
mod relaunch;

use crate::app::DocumentOps;
use crate::preview_pane::DocumentWorkerLifecycle;
use fixtures::{
    CLOSE_TIMEOUT, Fixture, INITIAL_HARNESS_FRAME_STEPS, await_html_frame, await_office_frame,
    await_workers_idle, fixtures, make_harness,
};
use std::path::PathBuf;
use std::time::Instant;

type CloseHarness = egui_kittest::Harness<'static, crate::shell::KatanaApp>;
type ResourceCounts = (usize, usize, usize, usize, usize, usize);
#[path = "doc_close_latency_tests/deadline_tests.rs"]
mod deadline_tests;
#[test]
fn actual_html_and_office_close_paths_record_frame_drop_and_worker_idle_timings() {
    let _render_lock = crate::test_render_env::RenderEnvLock::lock();
    let worker = std::env::var_os("KATANA_KDV_OFFICE_WORKER")
        .map(PathBuf::from)
        .expect("real Office worker path must be supplied by with-office-test-worker.sh");
    assert!(
        worker.is_file(),
        "real Office worker is missing: {}",
        worker.display()
    );

    let temporary = tempfile::tempdir().expect("create isolated KatanA close-timing fixture root");
    let fixtures: Vec<Fixture> = fixtures(temporary.path());
    let mut harness = make_harness(&temporary);
    for _ in 0..INITIAL_HARNESS_FRAME_STEPS {
        harness.step();
    }

    let baseline_workers = DocumentWorkerLifecycle::live_count();
    assert_eq!(
        baseline_workers, 0,
        "the isolated harness must start without document workers"
    );
    for fixture in fixtures {
        measure_close(&mut harness, &fixture, baseline_workers);
    }
}
#[test]
fn office_reopen_uses_only_app_scoped_local_conversions() {
    let _render_lock = crate::test_render_env::RenderEnvLock::lock();
    let temporary = tempfile::tempdir().expect("isolated workspace");
    let mut harness = make_harness(&temporary);
    for _ in 0..INITIAL_HARNESS_FRAME_STEPS {
        harness.step();
    }
    let mut used = 0;
    for fixture in fixtures(temporary.path()) {
        measure_close(&mut harness, &fixture, 0);
        let bytes = harness.state().presentation.office_cache.usage_for_test();
        if matches!(fixture.kind, "docx" | "pptx") {
            assert!(bytes > used);
            used = bytes;
            measure_close(&mut harness, &fixture, 0);
        }
        assert_eq!(
            harness.state().presentation.office_cache.usage_for_test(),
            used
        );
    }
}

fn open_fixture(harness: &mut CloseHarness, fixture: &Fixture) -> String {
    assert!(
        fixture.path.is_file(),
        "fixture copy missing: {}",
        fixture.path.display()
    );
    harness
        .state_mut()
        .handle_select_document(fixture.path.clone(), true);
    if fixture.kind == "html" {
        format!(
            "format=html browser_frame_generation={}",
            await_html_frame(harness)
        )
    } else {
        await_office_frame(harness, fixture.kind)
    }
}
fn assert_loaded(fixture: &Fixture, baseline_workers: usize, before_resources: ResourceCounts) {
    assert_eq!(
        before_resources.0, 1,
        "one real preview should be open for {}",
        fixture.kind
    );
    assert!(
        before_resources.3 > 0,
        "{} must have a rendered frame",
        fixture.kind
    );
    if fixture.kind == "html" {
        assert!(
            before_resources.1 > 0,
            "HTML browser surface was not loaded"
        );
    } else {
        assert!(
            before_resources.2 > 0,
            "Office document surface was not loaded"
        );
        assert!(
            DocumentWorkerLifecycle::live_count() > baseline_workers,
            "{} was not loaded by a real document worker",
            fixture.kind
        );
    }
}
fn close_fixture(harness: &mut CloseHarness, fixture: &Fixture) -> (Instant, u128, u128) {
    let index = harness
        .state_mut()
        .state
        .document
        .open_documents
        .iter()
        .position(|document| document.path == fixture.path)
        .expect("fixture is an open KatanA document");
    let close_started = Instant::now();
    let close_deadline = close_started + CLOSE_TIMEOUT;
    harness.state_mut().force_close_document(index);
    let close_ms = close_started.elapsed().as_millis();
    fixtures::assert_before_deadline(close_deadline, fixture.kind, "force close");
    harness.step();
    fixtures::assert_before_deadline(close_deadline, fixture.kind, "close and next frame");
    let close_to_next_frame_ms = close_started.elapsed().as_millis();

    (close_deadline, close_ms, close_to_next_frame_ms)
}
fn assert_closed(harness: &mut CloseHarness, fixture: &Fixture, after_resources: ResourceCounts) {
    assert!(
        !harness
            .state_mut()
            .state
            .document
            .open_documents
            .iter()
            .any(|document| document.path == fixture.path),
        "{} remained open after KatanA force close",
        fixture.kind
    );
    assert_eq!(
        after_resources,
        (0, 0, 0, 0, 0, 0),
        "{} left a preview resource after close",
        fixture.kind
    );
}
fn measure_close(harness: &mut CloseHarness, fixture: &Fixture, baseline_workers: usize) {
    let started = Instant::now();
    let loaded = open_fixture(harness, fixture);
    eprintln!(
        "OFFICE_HOST_FRAME {} elapsed_us={}",
        fixture.kind,
        started.elapsed().as_micros()
    );
    let before_resources = harness.state_mut().preview_resource_counts_for_test();
    assert_loaded(fixture, baseline_workers, before_resources);
    let (workers_before, kdv_before) = harness.state_mut().document_lifecycle_resources_for_test();

    let (close_deadline, close_ms, close_to_next_frame_ms) = close_fixture(harness, fixture);
    let after_resources = harness.state_mut().preview_resource_counts_for_test();
    assert_closed(harness, fixture, after_resources);
    let idle_wait_ms = await_workers_idle(harness, baseline_workers, fixture.kind, close_deadline);
    let (workers_after, kdv_after) = harness.state_mut().document_lifecycle_resources_for_test();
    assert_eq!(
        workers_after, baseline_workers,
        "{} worker did not become idle",
        fixture.kind
    );
    eprintln!(
        "ISSUE386_REAL_CLOSE format={} path={} loaded_frame={loaded} resources_before={before_resources:?} resources_after={after_resources:?} workers_before={workers_before} workers_after={workers_after} kdv_before={kdv_before:?} kdv_after={kdv_after:?} force_close_ms={close_ms} close_to_next_frame_ms={close_to_next_frame_ms} worker_idle_wait_ms={idle_wait_ms}",
        fixture.kind,
        fixture.path.display(),
    );
}
