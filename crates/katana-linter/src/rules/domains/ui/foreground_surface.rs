use crate::Violation;
use std::path::Path;

mod contracts;
mod scans;

pub struct ForegroundSurfaceOps;

impl ForegroundSurfaceOps {
    pub fn lint(workspace_root: &Path) -> Vec<Violation> {
        let Some(sources) = contracts::ForegroundSurfaceContractOps::load(workspace_root) else {
            return Vec::new();
        };
        let mut violations = contracts::ForegroundSurfaceContractOps::lint(&sources);
        scans::ForegroundSurfaceScanOps::lint(workspace_root, &mut violations);

        violations
    }
}
