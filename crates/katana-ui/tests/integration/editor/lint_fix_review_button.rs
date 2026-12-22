use crate::integration::harness_utils::{fresh_temp_dir, setup_harness, wait_for_workspace_load};
use eframe::egui;
use egui_kittest::kittest::Queryable;
use katana_markdown_linter::rules::markdown::{
    DiagnosticFix, DiagnosticRange, DiagnosticSeverity, MarkdownDiagnostic, OfficialRuleMeta,
    RuleParityStatus,
};
use katana_ui::app_state::{AppAction, ViewMode};
use katana_ui::i18n::I18nOps;
use katana_ui::state::diagnostics::ProblemsScope;
use std::path::PathBuf;

const UI_SETTLE_FRAME_LIMIT: usize = 10;

#[path = "lint_review_actions.rs"]
mod lint_review_actions;

#[path = "problems_scope.rs"]
mod problems_scope;

#[path = "diagnostics_support.rs"]
mod diagnostics_support;
use diagnostics_support::*;
