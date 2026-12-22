use super::frame_progress::step_for_seconds;
use super::*;

pub(super) fn apply_lint_fixes_for_active_file(
    harness: &mut Harness<'_, KatanaApp>,
    recording: Option<&mut ActiveRecording>,
) -> Result<()> {
    let batch = {
        let app = harness.state_mut().app_state_mut();
        let active_path = app
            .active_document()
            .context("expected an active document before applying lint fixes")?
            .path
            .clone();
        let fixes: Vec<_> = app
            .diagnostics
            .get_file_diagnostics(&active_path)
            .iter()
            .filter(|diagnostic| diagnostic.official_meta.is_some())
            .filter_map(|diagnostic| diagnostic.fix_info.clone())
            .collect();
        if fixes.is_empty() {
            bail!("active document has no applicable lint fixes: {active_path:?}");
        }
        katana_ui::app_action::LintFixBatch {
            source: app
                .diagnostics
                .content_snapshot(&active_path)
                .map(str::to_string),
            path: active_path,
            fixes,
        }
    };
    harness
        .state_mut()
        .trigger_action(AppAction::ApplyLintFixesForFiles(vec![batch]));
    step_for_seconds(harness, recording, 1.0)?;
    Ok(())
}
