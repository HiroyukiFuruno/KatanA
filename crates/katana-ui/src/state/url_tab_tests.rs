use super::*;

#[test]
fn binary_url_tabs_keep_refresh_identity_without_retaining_payloads() {
    let mut state = UrlTabState::new();
    let path = std::path::PathBuf::from("Katana://URL/report.pdf");
    state.open_document_source("https://example.test/first.pdf".to_owned(), path.clone());
    assert_eq!(
        Some("https://example.test/first.pdf"),
        state.document_source_url_for_document(&path)
    );

    state.open_document_source("https://example.test/final.pdf".to_owned(), path.clone());
    assert_eq!(1, state.document_tabs.len());
    assert_eq!(
        Some("https://example.test/final.pdf"),
        state.document_source_url_for_document(&path)
    );
    assert_eq!(
        Some("https://example.test/final.pdf"),
        state.history.front().map(String::as_str)
    );
}

fn source(url: &str) -> HtmlSource {
    HtmlSource {
        raw_html: "<html></html>".to_string(),
        source_url: url.to_string(),
        origin: "https://example.com".to_string(),
    }
}

#[test]
fn opening_existing_url_replaces_its_source_and_keeps_a_single_tab() {
    let mut state = UrlTabState::new();
    let path = std::path::PathBuf::from("Katana://URL/example.html");
    state.open_source(source("https://example.com"), path.clone());
    state.open_source(
        HtmlSource {
            raw_html: "<html><body>updated</body></html>".to_string(),
            ..source("https://example.com")
        },
        path.clone(),
    );

    assert_eq!(state.tabs.len(), 1);
    assert_eq!(state.active_tab, Some(0));
    assert!(state.tabs[0].source.raw_html.contains("updated"));
    assert_eq!(
        state.history,
        VecDeque::from(["https://example.com".to_string()])
    );
    assert_eq!(
        state.source_for_document(&path).unwrap().origin,
        "https://example.com"
    );
}

#[test]
fn http_status_error_includes_url_server_and_cloudflare_marker_when_printed() {
    let error = HtmlSourceError::HttpStatus {
        status: 403,
        status_text: "Forbidden".to_string(),
        url: "https://example.com/".to_string(),
        server: Some("cloudflare".to_string()),
        cloudflare_challenge: true,
    };
    let rendered = error.to_string();

    assert!(rendered.contains("Main document request failed"));
    assert!(rendered.contains("HTTP 403: Forbidden"));
    assert!(rendered.contains("URL: https://example.com/"));
    assert!(rendered.contains("Server: cloudflare"));
    assert!(rendered.contains("browser verification challenge"));
    assert!(rendered.contains("cf-mitigated=challenge"));
    assert!(rendered.contains("CSS and JavaScript were not started"));
}
