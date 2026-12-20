use super::fixtures::{INITIAL_HARNESS_FRAME_STEPS, await_workers_idle, make_harness};
use crate::preview_pane::DocumentWorkerLifecycle;
use std::panic::AssertUnwindSafe;
use std::time::{Duration, Instant};

#[test]
fn expired_deadline_is_rejected_even_when_worker_is_already_idle() {
    let _render_lock = crate::test_render_env::RenderEnvLock::lock();
    let temporary = tempfile::tempdir().expect("create isolated close-deadline fixture root");
    let mut harness = make_harness(&temporary);
    for _ in 0..INITIAL_HARNESS_FRAME_STEPS {
        harness.step();
    }

    let baseline_workers = DocumentWorkerLifecycle::live_count();
    let lifecycle_resources = harness.state_mut().document_lifecycle_resources_for_test();
    assert_eq!(
        lifecycle_resources.0, baseline_workers,
        "the isolated harness must have no worker beyond its baseline"
    );
    assert_eq!(
        harness.state_mut().preview_resource_counts_for_test(),
        (0, 0, 0, 0, 0, 0),
        "the isolated harness must have no open preview"
    );

    let expired_deadline = Instant::now() - Duration::from_secs(1);
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
        await_workers_idle(&mut harness, baseline_workers, "HTML", expired_deadline);
    }));

    assert!(
        result.is_err(),
        "an expired close deadline must fail even if workers are already idle"
    );
}
