use super::runtime_metrics::assert_runtime_snapshot;
use super::runtime_metrics::capture_runtime_snapshot;
use super::*;

impl Execution<'_> {
    pub(super) fn record_runtime_snapshot(
        &mut self,
        s: &crate::request::RecordRuntimeSnapshotStep,
    ) -> Result<()> {
        ensure!(
            !s.name.is_empty(),
            "runtime snapshot name must not be empty"
        );
        let snapshot = capture_runtime_snapshot(&mut self.harness, self.observed_frames)?;
        self.memory_observer
            .observe(self.step_index, "record_runtime_snapshot")?;
        println!("  runtime snapshot {:?}: {snapshot:?}", s.name);
        self.runtime_snapshots.insert(s.name.clone(), snapshot);

        Ok(())
    }
    pub(super) fn assert_runtime_snapshot(
        &mut self,
        s: &crate::request::AssertRuntimeSnapshotStep,
    ) -> Result<()> {
        let baseline = self
            .runtime_snapshots
            .get(&s.baseline)
            .with_context(|| format!("runtime snapshot {:?} was not recorded", s.baseline))?;
        self.memory_observer
            .observe(self.step_index, "assert_runtime_snapshot")?;
        let current = capture_runtime_snapshot(&mut self.harness, self.observed_frames)?;
        assert_runtime_snapshot(baseline, &current, s)?;
        println!(
            "  runtime snapshot matched {:?}: current={current:?}",
            s.baseline
        );

        Ok(())
    }
}
