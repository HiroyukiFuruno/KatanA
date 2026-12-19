use super::*;
use crate::app::url_source::types::MAX_HTML_SOURCE_BYTES;

fn request() -> ValidatedHttpUrl {
    ValidatedHttpUrl::parse("https://example.com/page").expect("valid URL")
}

const HTTP_SUCCESS: std::ops::Range<u16> = 200..300;

fn response(status: u16, headers: &[(&str, &str)]) -> ehttp::PartialResponse {
    ehttp::PartialResponse {
        url: "https://example.com/page".to_owned(),
        ok: HTTP_SUCCESS.contains(&status),
        status,
        status_text: "status".to_owned(),
        headers: ehttp::Headers::new(headers),
    }
}

#[test]
fn streams_html_to_completion() {
    let mut collector = UrlResponseCollector::new(request());
    assert!(
        collector
            .accept(Ok(ehttp::streaming::Part::Response(response(
                200,
                &[("content-type", "text/html"), ("content-length", "11")],
            ))))
            .is_none()
    );
    assert!(
        collector
            .accept(Ok(ehttp::streaming::Part::Chunk(b"<p>ok".to_vec())))
            .is_none()
    );
    assert!(
        collector
            .accept(Ok(ehttp::streaming::Part::Chunk(b"</p>".to_vec())))
            .is_none()
    );
    let result = collector
        .accept(Ok(ehttp::streaming::Part::Chunk(Vec::new())))
        .expect("completed response")
        .expect("HTML source");
    let FetchedUrlSource::Html(source) = result else {
        panic!("expected HTML source");
    };
    assert_eq!("<p>ok</p>", source.raw_html);
}

#[test]
fn rejects_oversized_declared_content_length() {
    let mut declared = UrlResponseCollector::new(request());
    let length = (MAX_HTML_SOURCE_BYTES + 1).to_string();
    assert!(matches!(
        declared.accept(Ok(ehttp::streaming::Part::Response(response(
            200,
            &[("content-type", "text/html"), ("content-length", &length)],
        )))),
        Some(Err(HtmlSourceError::BodyTooLarge { .. }))
    ));
}
#[test]
fn rejects_oversized_chunks_when_content_length_is_invalid() {
    let mut streamed = UrlResponseCollector::new(request());
    assert!(
        streamed
            .accept(Ok(ehttp::streaming::Part::Response(response(
                200,
                &[("content-type", "text/html"), ("content-length", "invalid")],
            ))))
            .is_none()
    );
    assert!(
        streamed
            .accept(Ok(ehttp::streaming::Part::Chunk(vec![
                0;
                MAX_HTML_SOURCE_BYTES
            ])))
            .is_none()
    );
    assert!(matches!(
        streamed.accept(Ok(ehttp::streaming::Part::Chunk(vec![0]))),
        Some(Err(HtmlSourceError::BodyTooLarge { .. }))
    ));
}

#[test]
fn rejects_status_network_and_protocol_failures() {
    let mut status = UrlResponseCollector::new(request());
    assert!(matches!(
        status.accept(Ok(ehttp::streaming::Part::Response(response(404, &[])))),
        Some(Err(HtmlSourceError::HttpStatus { status: 404, .. }))
    ));
    let mut network = UrlResponseCollector::new(request());
    assert!(matches!(
        network.accept(Err("offline".to_owned())),
        Some(Err(HtmlSourceError::Network(_)))
    ));
    let mut missing_headers = UrlResponseCollector::new(request());
    assert!(matches!(
        missing_headers.accept(Ok(ehttp::streaming::Part::Chunk(vec![1]))),
        Some(Err(HtmlSourceError::Network(_)))
    ));
    let mut duplicate = UrlResponseCollector::new(request());
    assert!(
        duplicate
            .accept(Ok(ehttp::streaming::Part::Response(response(200, &[]))))
            .is_none()
    );
    assert!(matches!(
        duplicate.accept(Ok(ehttp::streaming::Part::Response(response(200, &[])))),
        Some(Err(HtmlSourceError::Network(_)))
    ));
}
