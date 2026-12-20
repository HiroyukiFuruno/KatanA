use super::*;
use crate::state::url_tab::{FetchedUrlSource, HtmlSourceError};

fn request() -> ValidatedHttpUrl {
    ValidatedHttpUrl::parse("https://example.com/page").expect("valid request")
}

fn response(status: u16, content_type: &str, bytes: Vec<u8>) -> ehttp::Response {
    ehttp::Response {
        url: "https://example.com/page".to_string(),
        ok: (HTTP_SUCCESS_MIN..HTTP_SUCCESS_MAX_EXCLUSIVE).contains(&status),
        status,
        status_text: "status".to_string(),
        headers: ehttp::Headers::new(&[("content-type", content_type)]),
        bytes,
    }
}

#[test]
fn validator_accepts_only_http_and_https_urls_with_a_host() {
    assert!(ValidatedHttpUrl::parse("https://example.com/path").is_ok());
    assert!(ValidatedHttpUrl::parse("http://localhost:3000").is_ok());
    assert_eq!(
        ValidatedHttpUrl::parse("file:///tmp/example.html"),
        Err(UrlValidationError::UnsupportedScheme)
    );
    assert_eq!(
        ValidatedHttpUrl::parse("https://"),
        Err(UrlValidationError::Malformed)
    );
    assert_eq!(
        ValidatedHttpUrl::parse("https://[::1"),
        Err(UrlValidationError::Malformed)
    );
    assert_eq!(
        ValidatedHttpUrl::parse("https://example.com:invalid"),
        Err(UrlValidationError::Malformed)
    );
}

#[test]
fn local_html_validator_accepts_file_urls_and_decodes_paths() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("local document.html");
    let url = url::Url::from_file_path(&path).expect("file URL");

    let validated = ValidatedLocalHtmlUrl::parse(url.as_str()).expect("local HTML URL");

    assert_eq!(validated.path(), path);
    assert_eq!(validated.as_str(), url.as_str());
    assert_eq!(
        ValidatedLocalHtmlUrl::parse("https://example.com/index.html"),
        Err(UrlValidationError::UnsupportedScheme)
    );
    assert_eq!(
        ValidatedLocalHtmlUrl::parse("file://example.com/index.html"),
        Err(UrlValidationError::UnsupportedFileHost)
    );
}

#[test]
fn local_file_url_canonicalization_preserves_query_and_fragment() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let source_path = directory.path().join("source document.html");
    let canonical_path = directory.path().join("canonical document.html");
    let mut source_url = url::Url::from_file_path(source_path).expect("source file URL");
    source_url.set_query(Some("slide=2"));
    source_url.set_fragment(Some("deck"));
    let local = ValidatedLocalHtmlUrl::parse(source_url.as_str()).expect("local URL");
    let canonical = local
        .canonical_url_for(&canonical_path)
        .expect("canonical URL");
    let mut expected = url::Url::from_file_path(canonical_path).expect("canonical file URL");
    expected.set_query(source_url.query());
    expected.set_fragment(source_url.fragment());

    assert_eq!(canonical, expected.as_str());
}

#[test]
fn response_keeps_raw_html_and_final_document_url_as_origin() {
    let source = request()
        .process_response(Ok(response(
            200,
            "text/html; charset=utf-8",
            b"<html></html>".to_vec(),
        )))
        .expect("HTML response");
    let FetchedUrlSource::Html(source) = source else {
        panic!("expected HTML source");
    };

    assert_eq!(source.raw_html, "<html></html>");
    assert_eq!(source.origin, "https://example.com/page");
}

#[test]
fn response_inherits_requested_fragment_when_http_final_url_omits_it() {
    let request =
        ValidatedHttpUrl::parse("https://example.com/start#linked-target").expect("request");
    let mut redirected = response(200, "text/html", b"<html></html>".to_vec());
    redirected.url = "https://example.com/final".to_string();

    let source = request.process_response(Ok(redirected)).expect("source");
    let FetchedUrlSource::Html(source) = source else {
        panic!("expected HTML source");
    };

    assert_eq!(source.origin, "https://example.com/final#linked-target");
    assert_eq!(source.source_url, source.origin);
}

#[test]
fn response_fragment_overrides_requested_fragment() {
    let request = ValidatedHttpUrl::parse("https://example.com/start#old").expect("request");
    let mut redirected = response(200, "text/html", b"<html></html>".to_vec());
    redirected.url = "https://example.com/final#new".to_string();

    let source = request.process_response(Ok(redirected)).expect("source");
    let FetchedUrlSource::Html(source) = source else {
        panic!("expected HTML source");
    };

    assert_eq!(source.origin, "https://example.com/final#new");
}

#[path = "response_tests.rs"]
mod response_tests;
