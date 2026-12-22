use super::*;

pub(super) fn wait_for_label(
    harness: &mut egui_kittest::Harness<'static, katana_ui::shell::KatanaApp>,
    label: &str,
) {
    for _ in 0..UI_SETTLE_FRAME_LIMIT {
        if harness.query_all_by_label(label).next().is_some() {
            return;
        }
        harness.step();
    }
    panic!("label did not appear after UI settled: {label}");
}

pub(super) fn open_document_with_fixable_diagnostic(
    harness: &mut egui_kittest::Harness<'static, katana_ui::shell::KatanaApp>,
) -> PathBuf {
    let temp_dir = fresh_temp_dir("katana_test_editor_fix_button");
    let file_path = temp_dir.join("doc.md");
    std::fs::write(&file_path, "alpha\n").expect("fixture must be written");
    let file_path = file_path
        .canonicalize()
        .expect("fixture path must be canonicalized");

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(temp_dir));
    wait_for_workspace_load(harness);
    harness
        .state_mut()
        .trigger_action(AppAction::SelectDocument(file_path.clone()));
    harness.run_steps(5);
    harness
        .state_mut()
        .app_state_mut()
        .set_active_view_mode(ViewMode::CodeOnly);
    harness
        .state_mut()
        .app_state_mut()
        .diagnostics
        .update_diagnostics_for_content(
            file_path.clone(),
            "alpha\n",
            vec![fixable_diagnostic(file_path.clone())],
        );
    harness.run_steps(5);
    file_path
}

pub(super) fn open_three_documents_with_fixable_diagnostics(
    harness: &mut egui_kittest::Harness<'static, katana_ui::shell::KatanaApp>,
) -> Vec<PathBuf> {
    let temp_dir = fresh_temp_dir("katana_test_open_tabs_fix_all");
    let mut paths = Vec::new();
    for filename in ["first.md", "second.md", "third.md"] {
        let file_path = temp_dir.join(filename);
        std::fs::write(&file_path, "alpha\n").expect("fixture must be written");
        paths.push(
            file_path
                .canonicalize()
                .expect("fixture path must be canonicalized"),
        );
    }

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(temp_dir));
    wait_for_workspace_load(harness);
    for path in &paths {
        harness
            .state_mut()
            .trigger_action(AppAction::SelectDocument(path.clone()));
        harness.run_steps(3);
    }
    harness.run_steps(5);

    for path in &paths {
        harness
            .state_mut()
            .app_state_mut()
            .diagnostics
            .update_diagnostics_for_content(
                path.clone(),
                "alpha\n",
                vec![fixable_diagnostic(path.clone())],
            );
    }
    harness.step();
    paths
}

pub(super) fn lint_fix_batch(
    path: PathBuf,
    source: &str,
    replacement: &str,
) -> katana_ui::app_action::LintFixBatch {
    katana_ui::app_action::LintFixBatch {
        path,
        fixes: vec![DiagnosticFix {
            start_line: 1,
            start_column: 1,
            end_line: 1,
            end_column: 6,
            replacement: replacement.to_string(),
        }],
        source: Some(source.to_string()),
    }
}

pub(super) fn problem_count_label(count: usize) -> String {
    I18nOps::tf(
        &I18nOps::get().status.problems_count_format,
        &[("count", &count.to_string())],
    )
}

pub(super) fn fixable_diagnostic(file_path: PathBuf) -> MarkdownDiagnostic {
    MarkdownDiagnostic {
        file: file_path,
        rule_id: "MD001".to_string(),
        severity: DiagnosticSeverity::Warning,
        message: "message".to_string(),
        range: DiagnosticRange {
            start_line: 1,
            start_column: 1,
            end_line: 1,
            end_column: 6,
        },
        fix_info: Some(DiagnosticFix {
            start_line: 1,
            start_column: 1,
            end_line: 1,
            end_column: 6,
            replacement: "beta".to_string(),
        }),
        official_meta: Some(OfficialRuleMeta {
            code: "MD001",
            title: "title",
            description: "description",
            docs_url: "",
            aliases: &[],
            parity: RuleParityStatus::Official,
            is_fixable: true,
            properties: &[],
        }),
    }
}

pub(super) fn second_line_fixable_diagnostic() -> MarkdownDiagnostic {
    let mut diagnostic = fixable_diagnostic(PathBuf::from("/tmp/unloaded.md"));
    diagnostic.range = DiagnosticRange {
        start_line: 2,
        start_column: 1,
        end_line: 2,
        end_column: 7,
    };
    diagnostic.fix_info = Some(DiagnosticFix {
        start_line: 2,
        start_column: 1,
        end_line: 2,
        end_column: 7,
        replacement: "fixed".to_string(),
    });
    diagnostic
}
