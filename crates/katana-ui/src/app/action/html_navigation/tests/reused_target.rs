use super::{HtmlSource, KatanaApp, source_with_body, test_app};
use katana_platform::{PaneOrder, SplitDirection};
use std::path::{Path, PathBuf};
#[test]
fn navigation_to_an_open_target_reuses_target_and_preserves_source_document() {
    let (mut app, source_path, target_path) = open_pinned_target();
    let navigated_target = source_with_body("https://example.com/navigated", "navigated");
    let target_preview_history = app
        .html_browser_navigation_history_for_test()
        .expect("target preview history");

    app.state
        .url_tab
        .open_source(navigated_target.clone(), target_path.to_path_buf());
    app.state.document.scroll_to_active_tab = false;
    app.replace_html_document(
        navigated_target,
        target_path.to_path_buf(),
        Some(source_path.to_path_buf()),
    );

    assert_preserved_tabs(&app, &source_path, &target_path);
    assert_preserved_previews(&app, &source_path, &target_path);
    assert_eq!(
        app.html_browser_navigation_history_for_test(),
        Some({
            let mut history = target_preview_history;
            history.push("https://example.com/navigated".to_owned());
            history
        })
    );
}

fn open_pinned_target() -> (KatanaApp, PathBuf, PathBuf) {
    let mut app = test_app();
    let source_path = std::path::PathBuf::from("Katana://URL/source.html");
    let target_path = std::path::PathBuf::from("Katana://URL/target.html");
    let source_document = source_with_body("https://example.com/source", "source");
    let target_document = source_with_body("https://example.com/target", "target");

    app.state
        .url_tab
        .open_source(source_document.clone(), source_path.to_path_buf());
    app.replace_html_document(source_document, source_path.to_path_buf(), None);
    app.state
        .set_active_view_mode(crate::state::ViewMode::CodeOnly);

    app.state
        .url_tab
        .open_source(target_document.clone(), target_path.to_path_buf());
    app.replace_html_document(target_document, target_path.to_path_buf(), None);
    app.state.document.open_documents[1].is_pinned = true;
    app.state
        .set_active_view_mode(crate::state::ViewMode::Split);
    app.state
        .set_active_split_direction(SplitDirection::Vertical);
    app.state.set_active_pane_order(PaneOrder::PreviewFirst);
    (app, source_path, target_path)
}
fn assert_preserved_tabs(app: &KatanaApp, source_path: &Path, target_path: &Path) {
    assert_eq!(app.state.document.open_documents.len(), 2);
    assert_eq!(
        app.state
            .document
            .open_documents
            .iter()
            .map(|document| document.path.clone())
            .collect::<Vec<_>>(),
        vec![source_path.to_path_buf(), target_path.to_path_buf()]
    );
    assert_eq!(app.state.active_path(), Some(target_path.to_path_buf()));
    assert!(app.state.document.scroll_to_active_tab);
    assert_eq!(
        app.state.document.open_documents[0].buffer,
        "<html><body>source</body></html>"
    );
    assert_eq!(
        app.state.document.open_documents[1].buffer,
        "<html><body>target</body></html>"
    );
    assert!(app.state.document.open_documents[1].is_pinned);
    assert_eq!(app.state.active_view_mode(), crate::state::ViewMode::Split);
    assert_eq!(app.state.active_split_direction(), SplitDirection::Vertical);
    assert_eq!(app.state.active_pane_order(), PaneOrder::PreviewFirst);
}
fn assert_preserved_previews(app: &KatanaApp, source_path: &Path, target_path: &Path) {
    assert_eq!(app.tab_previews.len(), 2);
    assert!(
        app.tab_previews
            .iter()
            .any(|preview| preview.path == source_path)
    );
    assert!(
        app.tab_previews
            .iter()
            .any(|preview| preview.path == target_path)
    );
    assert_eq!(
        app.state.url_tab.source_for_document(source_path),
        Some(&HtmlSource {
            raw_html: "<html><body>source</body></html>".to_owned(),
            source_url: "https://example.com/source".to_owned(),
            origin: "https://example.com/source".to_owned(),
        })
    );
}
