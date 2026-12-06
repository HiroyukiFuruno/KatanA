use super::diff_review_test_support::{
    apply_batch_fixes, apply_single_fix, batch_fix, document_fixture, document_pair_fixture,
    line_fix, make_app,
};
use crate::app::{ActionOps, DocumentOps};
use crate::app_action::AppAction;
use katana_platform::DiffViewMode;

#[test]
fn lint_fix_opens_review_before_changing_active_file() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha\n");

    app.handle_select_document(path.clone(), true);
    apply_single_fix(&mut app, &ctx, line_fix(1, 6, "beta"));

    let doc = app
        .state
        .active_document()
        .expect("document must stay active");
    assert_eq!(doc.path, crate::app::LintFixReviewPath::path());
    assert_eq!(doc.buffer, "");
    assert!(app.state.layout.diff_review.is_some());

    app.process_action(&ctx, AppAction::ConfirmCurrentDiffReviewFile);

    let doc = app
        .state
        .active_document()
        .expect("document must stay active");
    assert_eq!(doc.buffer, "beta\n");
    let restored = undo_text(&ctx, None, &path, "beta\n");
    assert_eq!(restored, "alpha\n");
}

#[test]
fn lint_fix_reject_keeps_active_file_unchanged() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha\n");

    app.handle_select_document(path, true);
    apply_single_fix(&mut app, &ctx, line_fix(1, 6, "beta"));
    app.process_action(&ctx, AppAction::RejectCurrentDiffReviewFile);

    let doc = app
        .state
        .active_document()
        .expect("document must stay active");
    assert_eq!(doc.buffer, "alpha\n");
    assert!(app.state.layout.diff_review.is_none());
}

#[test]
fn lint_fix_for_files_applies_only_accepted_files() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, first_path, second_path) = document_pair_fixture("alpha\n", "gamma\n");

    app.handle_select_document(first_path.clone(), true);
    apply_batch_fixes(
        &mut app,
        &ctx,
        vec![
            batch_fix(first_path.clone(), line_fix(1, 6, "beta"), None),
            batch_fix(second_path.clone(), line_fix(1, 6, "delta"), None),
        ],
    );

    app.process_action(&ctx, AppAction::ConfirmCurrentDiffReviewFile);
    app.process_action(&ctx, AppAction::RejectCurrentDiffReviewFile);

    app.handle_select_document(first_path, true);
    let first_doc = app
        .state
        .active_document()
        .expect("first document must be active");
    assert_eq!(first_doc.buffer, "beta\n");
    assert_eq!(
        std::fs::read_to_string(second_path).expect("second fixture must be readable"),
        "gamma\n"
    );
}

#[test]
fn lint_fix_review_uses_setting_without_persisting_temporary_mode() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha\n");
    app.state
        .config
        .settings
        .settings_mut()
        .behavior
        .diff_view_mode = DiffViewMode::Inline;

    app.handle_select_document(path, true);
    apply_single_fix(&mut app, &ctx, line_fix(1, 6, "beta"));

    let review = app
        .state
        .layout
        .diff_review
        .as_mut()
        .expect("diff review must open");
    assert_eq!(review.mode, DiffViewMode::Inline);
    review.mode = DiffViewMode::Split;

    assert_eq!(
        app.state.config.settings.settings().behavior.diff_view_mode,
        DiffViewMode::Inline
    );
}

#[test]
fn lint_fix_review_uses_convergent_linter_fix_for_md022_batch() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("Text\n# A\n# B\nText\n");
    let source = "Text\n# A\n# B\nText\n";
    app.handle_select_document(path.clone(), true);

    let fixes =
        crate::linter_bridge::MarkdownLinterBridgeOps::evaluate_document(&app.state, &path, source)
            .into_iter()
            .filter(|diagnostic| diagnostic.rule_id == "MD022")
            .filter_map(|diagnostic| diagnostic.fix_info)
            .collect::<Vec<_>>();
    assert_eq!(fixes.len(), 2);

    app.process_action(&ctx, AppAction::ApplyLintFixes(fixes));

    let reviewed_file = app
        .state
        .layout
        .diff_review
        .as_ref()
        .and_then(|review| review.current_file())
        .expect("diff review must open");
    assert_eq!(reviewed_file.after, "Text\n\n# A\n\n# B\n\nText\n");
}

#[test]
fn lint_fix_reject_all_keeps_all_files_unchanged() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, first_path, second_path) = document_pair_fixture("alpha\n", "gamma\n");

    app.handle_select_document(first_path.clone(), true);
    apply_batch_fixes(
        &mut app,
        &ctx,
        vec![
            batch_fix(first_path.clone(), line_fix(1, 6, "beta"), None),
            batch_fix(second_path.clone(), line_fix(1, 6, "delta"), None),
        ],
    );

    app.process_action(&ctx, AppAction::RejectAllDiffReviewFiles);

    let first_doc = app
        .state
        .active_document()
        .expect("first document must be active");
    assert_eq!(first_doc.buffer, "alpha\n");
    let second_content =
        std::fs::read_to_string(&second_path).expect("second file must be readable");
    assert_eq!(second_content, "gamma\n");
    assert!(app.state.layout.diff_review.is_none());
}

fn undo_text(
    ctx: &eframe::egui::Context,
    workspace_root: Option<&std::path::Path>,
    path: &std::path::Path,
    current: &str,
) -> String {
    let id = crate::editor_undo::EditorUndoIdentity::text_edit_id(workspace_root, path);
    let state = eframe::egui::TextEdit::load_state(ctx, id).expect("undo state must exist");
    let mut undoer = state.undoer();
    let cursor = eframe::egui::text::CCursorRange::one(eframe::egui::text::CCursor::new(
        current.chars().count(),
    ));
    let restored = undoer
        .undo(&(cursor, current.to_string()))
        .expect("undo point must exist");
    restored.1.clone()
}
