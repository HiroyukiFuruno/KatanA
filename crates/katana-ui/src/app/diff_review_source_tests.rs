use super::diff_review_test_support::{apply_batch_fix, document_fixture, line_fix, make_app};
use crate::app::{ActionOps, DocumentOps};
use crate::app_action::AppAction;

#[test]
fn lint_fix_batch_source_is_used_for_review_content() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("disk\n");

    apply_batch_fix(
        &mut app,
        &ctx,
        path.clone(),
        line_fix(1, 7, "fixed"),
        Some("source\n"),
    );

    let review = app
        .state
        .layout
        .diff_review_snapshot()
        .expect("diff review must open from batch source");
    assert_eq!(review.target_path, path.to_string_lossy());
    assert_eq!(review.before, "source\n");
    assert_eq!(review.after, "fixed\n");
}

#[test]
fn lint_fix_bulk_uses_batch_source_for_unloaded_open_document() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("disk\n");
    app.state
        .document
        .open_documents
        .push(katana_core::document::Document::new_empty(&path));
    app.state.document.active_doc_idx = Some(0);

    apply_batch_fix(
        &mut app,
        &ctx,
        path.clone(),
        line_fix(2, 7, "fixed"),
        Some("first\nsecond\n"),
    );

    let review = app
        .state
        .layout
        .diff_review_snapshot()
        .expect("diff review must open from batch source");
    assert_eq!(review.target_path, path.to_string_lossy());
    assert_eq!(review.before, "first\nsecond\n");
    assert_eq!(review.after, "first\nfixed\n");
}

#[test]
fn lint_fix_bulk_applies_unloaded_open_document_after_loading_content() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("first\nsecond\n");
    app.state
        .document
        .open_documents
        .push(katana_core::document::Document::new_empty(&path));
    app.state.document.active_doc_idx = Some(0);

    apply_batch_fix(
        &mut app,
        &ctx,
        path.clone(),
        line_fix(2, 7, "fixed"),
        Some("first\nsecond\n"),
    );
    app.process_action(&ctx, AppAction::ConfirmCurrentDiffReviewFile);

    let doc = app
        .state
        .active_document()
        .expect("document must stay active");
    assert_eq!(doc.path, path);
    assert_eq!(doc.buffer, "first\nfixed\n");
}

#[test]
fn lint_fix_bulk_prefers_open_document_over_stale_batch_source() {
    let mut app = make_app();
    let ctx = eframe::egui::Context::default();
    let (_dir, path) = document_fixture("gamma\n");

    app.handle_select_document(path.clone(), true);
    apply_batch_fix(
        &mut app,
        &ctx,
        path.clone(),
        line_fix(1, 6, "delta"),
        Some("alpha\n"),
    );

    let review = app
        .state
        .layout
        .diff_review_snapshot()
        .expect("diff review must use the open document content");
    assert_eq!(review.before, "gamma\n");
    assert_eq!(review.after, "delta\n");

    app.process_action(&ctx, AppAction::ConfirmCurrentDiffReviewFile);
    let doc = app
        .state
        .active_document()
        .expect("document must stay active");
    assert_eq!(doc.path, path);
    assert_eq!(doc.buffer, "delta\n");
}
