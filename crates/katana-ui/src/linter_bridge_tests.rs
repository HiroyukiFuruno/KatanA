use super::*;
use katana_core::workspace::Workspace;
use katana_markdown_linter::Severity;
use katana_platform::settings::types::RuleSeverity;
use std::path::PathBuf;
use std::sync::Arc;

fn make_state() -> crate::app_state::AppState {
    crate::app_state::AppState::new(
        Default::default(),
        Default::default(),
        katana_platform::SettingsService::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    )
}

fn make_workspace_state(dir: &tempfile::TempDir) -> crate::app_state::AppState {
    let mut state = make_state();
    state
        .config
        .settings
        .settings_mut()
        .linter
        .use_workspace_local_config = true;
    state.workspace.data = Some(Workspace::new(dir.path(), Vec::new()));
    state
}

fn md001_meta() -> OfficialRuleMeta {
    katana_markdown_linter::rules::markdown::eval::MarkdownLinterOps::get_user_configurable_rules()
        .into_iter()
        .find(|rule| rule.id() == "MD001")
        .and_then(|rule| rule.official_meta())
        .unwrap()
}

fn diagnostic_with_fix(
    fix_info: Option<katana_markdown_linter::rules::markdown::DiagnosticFix>,
) -> MarkdownDiagnostic {
    let mut meta = md001_meta();
    meta.is_fixable = false;
    MarkdownDiagnostic {
        file: PathBuf::from("doc.md"),
        severity: DiagnosticSeverity::Warning,
        range: katana_markdown_linter::rules::markdown::DiagnosticRange {
            start_line: 1,
            start_column: 1,
            end_line: 1,
            end_column: 1,
        },
        message: "message".to_string(),
        rule_id: meta.code.to_string(),
        official_meta: Some(meta),
        fix_info,
    }
}

include!("linter_bridge_diagnostic_tests.rs");
include!("linter_bridge_fix_tests.rs");
include!("linter_bridge_localization_tests.rs");
