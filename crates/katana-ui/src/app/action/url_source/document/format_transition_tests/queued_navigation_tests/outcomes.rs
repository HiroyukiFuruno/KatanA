use super::*;
use crate::shell::KatanaApp;
pub(super) fn binary(
    app: &KatanaApp,
    first_format: BinaryDocumentFormat,
    format: BinaryDocumentFormat,
    first_url: &str,
    second_url: &str,
) {
    let migrated = super::super::super::remote_document_path(
        if first_format == format {
            first_url
        } else {
            second_url
        },
        format.extension(),
    );
    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(app.state.document.open_documents[0].path, migrated);
    assert!(app.state.document.scroll_to_active_tab);
    assert_eq!(
        app.state
            .url_tab
            .document_source_url_for_document(&migrated),
        Some(second_url)
    );
    assert!(app.state.url_tab.pending_url_requests.is_empty());
}
pub(super) fn html(app: &KatanaApp, second_url: &str) {
    let html_target = super::super::super::remote_document_path(second_url, "html");
    assert_eq!(app.state.document.open_documents.len(), 1);
    assert_eq!(app.state.active_path(), Some(html_target.clone()));
    assert_eq!(
        app.state.document.open_documents[0].buffer,
        "<html><body>second response HTML</body></html>"
    );
    assert!(app.state.document.open_documents[0].is_pinned);
    assert_eq!(
        app.state
            .url_tab
            .source_for_document(&html_target)
            .map(|html| html.source_url.as_str()),
        Some(second_url)
    );
    assert_eq!(
        BinaryDocumentFormat::from_path(&html_target),
        None,
        "HTML response must not retain the prior PDF identity"
    );
    assert!(app.state.url_tab.pending_url_requests.is_empty());
}

pub(super) fn preserved(app: &KatanaApp, html_path: PathBuf) {
    assert_eq!(
        app.state.url_tab.pending_url_requests[0].target_document,
        Some(html_path.clone())
    );
    assert!(
        app.state
            .document
            .open_documents
            .iter()
            .any(|document| { document.path == html_path && document.buffer == "preserved html" })
    );
}
