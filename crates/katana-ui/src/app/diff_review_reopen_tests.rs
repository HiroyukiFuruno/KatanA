use super::diff_review_test_support::{
    apply_batch_fix, apply_single_fix, document_fixture, line_fix, make_app,
};
use crate::app::{ActionOps, DocumentOps};
use crate::app_action::AppAction;

#[test]
fn lint_fix_review_path_uses_non_markdown_virtual_route() {
    let review_path = crate::app::LintFixReviewPath::path();

    assert_eq!(
        review_path,
        std::path::PathBuf::from("Katana://DiffReview/LintFixReview")
    );
    assert!(crate::app::LintFixReviewPath::is_review_path(&review_path));
    assert_ne!(
        review_path.file_name().and_then(|name| name.to_str()),
        Some("lint-fix.md")
    );
    assert_ne!(
        review_path
            .extension()
            .and_then(|extension| extension.to_str()),
        Some("md")
    );
}

#[test]
fn lint_fix_reopening_review_while_active_keeps_original_restore_target() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha\n");

    app.handle_select_document(path.clone(), true);
    apply_single_fix(&mut app, &ctx, line_fix(1, 6, "beta"));
    apply_batch_fix(&mut app, &ctx, path.clone(), line_fix(1, 6, "delta"), None);

    let review = app
        .state
        .layout
        .diff_review_snapshot()
        .expect("diff review must stay open");
    assert_eq!(review.target_path, path.to_string_lossy());
    assert_eq!(review.after, "delta\n");

    app.process_action(&ctx, AppAction::ConfirmCurrentDiffReviewFile);

    let doc = app
        .state
        .active_document()
        .expect("document must stay active");
    assert_eq!(doc.path, path);
    assert_eq!(doc.buffer, "delta\n");
}

#[test]
fn lint_fix_can_open_again_after_previous_review_is_applied() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha\ngamma\n");

    app.handle_select_document(path.clone(), true);
    apply_batch_fix(&mut app, &ctx, path.clone(), line_fix(1, 6, "beta"), None);
    app.process_action(&ctx, AppAction::ConfirmCurrentDiffReviewFile);

    apply_batch_fix(&mut app, &ctx, path, line_fix(2, 6, "delta"), None);

    let doc = app
        .state
        .active_document()
        .expect("diff review document must be active");
    assert_eq!(doc.path, crate::app::LintFixReviewPath::path());
    let review = app
        .state
        .layout
        .diff_review_snapshot()
        .expect("diff review must open again");
    assert_eq!(review.after, "beta\ndelta\n");
}

#[test]
fn lint_fix_without_explicit_path_targets_current_review_file() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha\n");

    app.handle_select_document(path.clone(), true);
    apply_single_fix(&mut app, &ctx, line_fix(1, 6, "beta"));
    apply_single_fix(&mut app, &ctx, line_fix(1, 6, "delta"));

    let review = app
        .state
        .layout
        .diff_review_snapshot()
        .expect("diff review must be replaced");
    assert_eq!(review.target_path, path.to_string_lossy());
    assert_eq!(review.after, "delta\n");
}

#[test]
fn lint_fix_replaces_legacy_review_tab_path() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("alpha\n");
    let legacy_path = std::path::PathBuf::from("Katana://DiffReview/lint-fix.md");
    let mut legacy_doc = katana_core::document::Document::new_empty(&legacy_path);
    legacy_doc.is_loaded = true;
    app.state.document.open_documents.push(legacy_doc);
    app.state.document.active_doc_idx = Some(0);

    apply_batch_fix(&mut app, &ctx, path.clone(), line_fix(1, 6, "beta"), None);

    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(
        app.state.document.open_documents[0].path,
        crate::app::LintFixReviewPath::path()
    );
    let review = app
        .state
        .layout
        .diff_review_snapshot()
        .expect("diff review must open");
    assert_eq!(review.target_path, path.to_string_lossy());
}
