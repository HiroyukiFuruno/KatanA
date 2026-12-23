use std::{
    collections::HashMap,
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
};

use katana_markdown_linter::{
    LintOptions,
    rules::markdown::{
        DiagnosticSeverity, MarkdownDiagnostic, MarkdownLinterOps, OfficialRuleMeta,
    },
};

pub(crate) struct MarkdownLinterBridgeOps;

impl MarkdownLinterBridgeOps {
    #[cfg(test)]
    pub(crate) fn evaluate_document(
        state: &crate::app_state::AppState,
        path: &Path,
        content: &str,
    ) -> Vec<MarkdownDiagnostic> {
        let options =
            crate::linter_options_bridge::MarkdownLinterOptionsBridgeOps::load_effective_options_for_content(
                state, path, content,
            );
        Self::evaluate_document_with_options(state, path, content, options)
    }

    pub(crate) fn evaluate_document_with_options(
        state: &crate::app_state::AppState,
        path: &Path,
        content: &str,
        options: LintOptions,
    ) -> Vec<MarkdownDiagnostic> {
        let linter_settings = &state.config.settings.settings().linter;
        let mut severity_map = Self::severity_map(&options);
        for (rule_id, severity) in &linter_settings.rule_severity {
            if options
                .rules
                .get(rule_id)
                .is_none_or(|rule_config| rule_config.enabled)
            {
                severity_map.insert(rule_id.as_str(), Self::configured_severity(severity));
            }
        }

        catch_unwind(AssertUnwindSafe(|| {
            MarkdownLinterOps::evaluate_all(
                path,
                content,
                linter_settings.enabled,
                &severity_map,
                &options.rules,
            )
        }))
        .unwrap_or_default()
    }

    #[cfg(test)]
    pub(crate) fn has_applicable_fix(diag: &MarkdownDiagnostic) -> bool {
        diag.fix_info.is_some()
    }

    pub(crate) fn diagnostic_fix_changes_content(
        content: &str,
        fix: &katana_markdown_linter::rules::markdown::DiagnosticFix,
    ) -> bool {
        let result = crate::diff_review::DiagnosticFixApplicationOps::apply_result(
            content,
            std::slice::from_ref(fix),
        );
        result.applied_fixes > 0 && result.content != content
    }

    pub(crate) fn has_applicable_fix_for_content(
        diag: &MarkdownDiagnostic,
        content: Option<&str>,
    ) -> bool {
        let Some(fix) = diag.fix_info.as_ref() else {
            return false;
        };
        content
            .map(|source| Self::diagnostic_fix_changes_content(source, fix))
            .unwrap_or(true)
    }

    pub(crate) fn fix_document(
        state: &crate::app_state::AppState,
        path: &Path,
        content: &str,
    ) -> Result<katana_markdown_linter::FixResult, String> {
        if !state.config.settings.settings().linter.enabled {
            return Ok(katana_markdown_linter::FixResult {
                content: content.to_string(),
                applied_fixes: 0,
                details: Vec::new(),
            });
        }

        let options =
            crate::linter_options_bridge::MarkdownLinterOptionsBridgeOps::load_effective_options_for_content(
                state, path, content,
            );
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            katana_markdown_linter::MarkdownLinter::fix(content, &options)
        }));
        Self::translate_fix_outcome(outcome)
    }

    fn translate_fix_outcome(
        outcome: std::thread::Result<
            Result<katana_markdown_linter::FixResult, katana_markdown_linter::Error>,
        >,
    ) -> Result<katana_markdown_linter::FixResult, String> {
        /* WHY: 依存先が返した診断は残し、パニックの内部情報は文書の画面に渡さない。 */
        match outcome {
            Ok(result) => result.map_err(|error| error.to_string()),
            Err(_) => Err("markdown linter fix panicked".to_string()),
        }
    }

    fn severity_map(options: &LintOptions) -> HashMap<&str, Option<DiagnosticSeverity>> {
        options
            .rules
            .iter()
            .map(|(rule_id, rule_config)| {
                let severity = rule_config
                    .enabled
                    .then(|| Self::default_severity(options.default_severity));
                (rule_id.as_str(), severity)
            })
            .collect()
    }

    fn default_severity(severity: katana_markdown_linter::Severity) -> DiagnosticSeverity {
        match severity {
            katana_markdown_linter::Severity::Error => DiagnosticSeverity::Error,
            katana_markdown_linter::Severity::Warning => DiagnosticSeverity::Warning,
            katana_markdown_linter::Severity::Info => DiagnosticSeverity::Info,
        }
    }

    fn configured_severity(
        severity: &katana_platform::settings::types::RuleSeverity,
    ) -> Option<DiagnosticSeverity> {
        match severity {
            katana_platform::settings::types::RuleSeverity::Ignore => None,
            katana_platform::settings::types::RuleSeverity::Warning => {
                Some(DiagnosticSeverity::Warning)
            }
            katana_platform::settings::types::RuleSeverity::Error => {
                Some(DiagnosticSeverity::Error)
            }
        }
    }

    pub(crate) fn diagnostic_message(
        diag: &katana_markdown_linter::rules::markdown::MarkdownDiagnostic,
    ) -> String {
        let locale = katana_markdown_linter::LocaleService::resolve_code(
            &crate::i18n::I18nOps::get_language(),
        );
        let result: katana_markdown_linter::LintResult = diag.clone().into();
        katana_markdown_linter::LocalizedDiagnostic::from_result(&result, locale).message
    }

    pub(crate) fn rule_description(meta: &OfficialRuleMeta) -> String {
        Self::rule_description_for_language(meta, &crate::i18n::I18nOps::get_language())
    }

    fn rule_description_for_language(meta: &OfficialRuleMeta, language_code: &str) -> String {
        katana_markdown_linter::I18nRuleDescriptionService::localized_rule_description(
            meta.code,
            meta.description,
            language_code,
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "linter_bridge_tests.rs"]
mod tests;
