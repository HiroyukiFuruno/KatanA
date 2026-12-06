use crate::app::ActionOps;
use crate::app_action::{AppAction, LintFixBatch};
use crate::shell::KatanaApp;
use katana_markdown_linter::rules::markdown::DiagnosticFix;
use std::path::PathBuf;
use std::sync::Arc;
use tempfile::TempDir;

pub(super) fn make_app() -> KatanaApp {
    let state = crate::app_state::AppState::new(
        katana_core::ai::AiProviderRegistry::new(),
        katana_core::plugin::PluginRegistry::new(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    KatanaApp::new(state)
}

pub(super) fn document_fixture(source: &str) -> (TempDir, PathBuf) {
    let directory = tempfile::tempdir().expect("tempdir must be created");
    let path = write_document(&directory, "doc.md", source);
    (directory, path)
}

pub(super) fn document_pair_fixture(
    first_source: &str,
    second_source: &str,
) -> (TempDir, PathBuf, PathBuf) {
    let directory = tempfile::tempdir().expect("tempdir must be created");
    let first = write_document(&directory, "first.md", first_source);
    let second = write_document(&directory, "second.md", second_source);
    (directory, first, second)
}

fn write_document(directory: &TempDir, name: &str, source: &str) -> PathBuf {
    let path = directory.path().join(name);
    std::fs::write(&path, source).expect("fixture must be written");
    path
}

pub(super) fn line_fix(line: usize, end_column: usize, replacement: &str) -> DiagnosticFix {
    DiagnosticFix {
        start_line: line,
        start_column: 1,
        end_line: line,
        end_column,
        replacement: replacement.to_string(),
    }
}

pub(super) fn apply_single_fix(
    app: &mut KatanaApp,
    ctx: &eframe::egui::Context,
    fix: DiagnosticFix,
) {
    app.process_action(ctx, AppAction::ApplyLintFixes(vec![fix]));
}

pub(super) fn apply_batch_fix(
    app: &mut KatanaApp,
    ctx: &eframe::egui::Context,
    path: PathBuf,
    fix: DiagnosticFix,
    source: Option<&str>,
) {
    app.process_action(
        ctx,
        AppAction::ApplyLintFixesForFiles(vec![LintFixBatch {
            path,
            fixes: vec![fix],
            source: source.map(str::to_owned),
        }]),
    );
}

pub(super) fn batch_fix(path: PathBuf, fix: DiagnosticFix, source: Option<&str>) -> LintFixBatch {
    LintFixBatch {
        path,
        fixes: vec![fix],
        source: source.map(str::to_owned),
    }
}

pub(super) fn apply_batch_fixes(
    app: &mut KatanaApp,
    ctx: &eframe::egui::Context,
    batches: Vec<LintFixBatch>,
) {
    app.process_action(ctx, AppAction::ApplyLintFixesForFiles(batches));
}
