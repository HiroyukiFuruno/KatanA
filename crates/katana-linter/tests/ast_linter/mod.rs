use katana_linter::AstLinterOps;
use katana_linter::rules::domains::changelog::ChangelogOps;
use katana_linter::rules::domains::locales::LocaleAudit;
use katana_linter::rules::domains::markdown::MarkdownOps;
use katana_linter::rules::domains::theme::{
    HardcodedColorOps, ThemeBuilderOps, UnusedThemeColorOps,
};
use katana_linter::rules::{
    FontNormalizationOps, ForegroundSurfaceOps, GlobalMenuParityOps, ProcessCommandOps,
    ReleaseScriptOps, UpdateCheckOps,
};
use katana_linter::utils::{LinterFileOps, LinterParserOps, ViolationReporterOps};
use std::sync::{LazyLock, Mutex};


static KAL_CURRENT_DIR_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

struct CurrentDirGuard {
    original_dir: std::path::PathBuf,
}

impl CurrentDirGuard {
    fn enter(target_dir: &std::path::Path) -> Self {
        let original_dir = std::env::current_dir().expect("Test requirement");
        std::env::set_current_dir(target_dir).expect("Test requirement");
        Self { original_dir }
    }
}

impl Drop for CurrentDirGuard {
    fn drop(&mut self) {
        std::env::set_current_dir(&self.original_dir).expect("Test requirement");
    }
}

fn target_crates(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    vec![
        root.join("crates/katana-linter/src"),
        root.join("crates/katana-linter/tests"),
        root.join("crates/katana-core/src"),
        root.join("crates/katana-core/tests"),
        root.join("crates/katana-platform/src"),
        root.join("crates/katana-platform/tests"),
        root.join("crates/katana-ui/src"),
        root.join("crates/katana-ui/tests"),
    ]
}

/* WHY: Headless-process enforcement must cover every path that can spawn an OS process,
 * including supplementary script crates that live outside the primary `crates/katana-*` tree.
 * Build scripts are scanned separately by `ast_linter_no_direct_process_command_in_build_scripts`
 * because they live at `crates/<name>/build.rs` (outside any `src/`). */
fn headless_process_target_dirs(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    vec![
        root.join("crates/katana-core/src"),
        root.join("crates/katana-linter/src"),
        root.join("crates/katana-platform/src"),
        root.join("crates/katana-ui/src"),
        root.join("scripts/screenshot/src"),
    ]
}
