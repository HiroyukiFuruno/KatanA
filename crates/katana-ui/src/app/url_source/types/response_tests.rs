use super::*;
#[test]
fn document_url_rejects_html_authentication_pages() {
    let request = ValidatedHttpUrl::parse("https://example.com/report.pdf").expect("document URL");
    let mut response = response(200, "text/html", b"<html>Sign in</html>".to_vec());
    response.url = "https://example.com/sign-in".to_owned();

    let failure = request
        .process_response(Ok(response))
        .expect_err("HTML must not replace a PDF document");

    assert!(matches!(failure, HtmlSourceError::DocumentSource { .. }));
    assert!(failure.to_string().contains("authentication or error page"));
    assert!(failure.to_string().contains("https://example.com/sign-in"));
}

#[test]
fn response_routes_pdf_to_a_binary_source() {
    let pdf_request = ValidatedHttpUrl::parse("https://example.com/report.pdf").expect("PDF URL");
    let mut pdf_response = response(200, "application/pdf", b"%PDF-1.7".to_vec());
    pdf_response.url = pdf_request.as_str().to_owned();
    let pdf = pdf_request
        .process_response(Ok(pdf_response))
        .expect("PDF response");
    let FetchedUrlSource::Document(pdf) = pdf else {
        panic!("expected PDF document source");
    };
    assert_eq!(
        pdf.format,
        katana_core::document_source::BinaryDocumentFormat::Pdf
    );
    assert_eq!(pdf.mime, "application/pdf");
    assert_eq!(pdf.source_url, pdf_request.as_str());
    assert_eq!(pdf.bytes, b"%PDF-1.7");
}

#[test]
fn response_routes_mime_only_ooxml_to_a_binary_source() {
    let docx_request = ValidatedHttpUrl::parse("https://example.com/download").expect("DOCX URL");
    let docx = docx_request
        .process_response(Ok(response(
            200,
            katana_core::document_source::BinaryDocumentFormat::Docx.mime(),
            vec![0x50, 0x4b, 0x03, 0x04],
        )))
        .expect("DOCX response");
    let FetchedUrlSource::Document(docx) = docx else {
        panic!("expected DOCX document source");
    };
    assert_eq!(
        docx.format,
        katana_core::document_source::BinaryDocumentFormat::Docx
    );
    assert_eq!(docx.mime, docx.format.mime());
}

#[test]
fn rejects_non_html_response_and_reports_http_error_details() {
    assert!(matches!(
        request().process_response(Ok(response(200, "application/json", vec![]))),
        Err(HtmlSourceError::NonHtmlContentType { .. })
    ));
    match request().process_response(Ok(response(404, "text/html", vec![]))) {
        Err(HtmlSourceError::HttpStatus {
            status: 404,
            status_text,
            url,
            server: None,
            cloudflare_challenge: false,
        }) => {
            assert_eq!(status_text, "status");
            assert_eq!(url, "https://example.com/page");
        }
        Err(error) => panic!("expected http status error, got {error:?}"),
        Ok(_) => panic!("expected error response"),
    }
}
#[test]
fn rejects_oversized_or_unavailable_document() {
    assert!(matches!(
        request().process_response(Ok(response(
            200,
            "text/html",
            vec![0; MAX_HTML_SOURCE_BYTES + 1]
        ))),
        Err(HtmlSourceError::BodyTooLarge { .. })
    ));
    assert!(matches!(
        request().process_response(Err("connection refused".to_string())),
        Err(HtmlSourceError::Network(_))
    ));
}

#[test]
fn reports_cloudflare_challenge_cookie() {
    let mut challenge_response = response(403, "text/html", vec![]);
    challenge_response.headers = ehttp::Headers::new(&[
        ("content-type", "text/html"),
        ("server", "cloudflare"),
        ("set-cookie", "id=abc; cf-mitigated=challenge; path=/"),
    ]);
    match request().process_response(Ok(challenge_response)) {
        Err(HtmlSourceError::HttpStatus {
            status: 403,
            status_text,
            url,
            server: Some(server),
            cloudflare_challenge: true,
        }) => {
            assert_eq!(status_text, "status");
            assert_eq!(url, "https://example.com/page");
            assert_eq!(server, "cloudflare");
        }
        Err(error) => panic!("expected http status error, got {error:?}"),
        Ok(_) => panic!("expected error response"),
    }
}
#[test]
fn reports_cloudflare_challenge_header() {
    let mut challenge_header_response = response(403, "text/html", vec![]);
    challenge_header_response.headers = ehttp::Headers::new(&[
        ("content-type", "text/html"),
        ("server", "cloudflare"),
        ("cf-mitigated", "challenge"),
    ]);
    assert!(matches!(
        request().process_response(Ok(challenge_header_response)),
        Err(HtmlSourceError::HttpStatus {
            cloudflare_challenge: true,
            ..
        })
    ));
}
#[test]
fn response_rejects_an_invalid_or_unsupported_final_redirect_url() {
    let mut invalid = response(200, "text/html", b"<p>redirected</p>".to_vec());
    invalid.url = "file:///tmp/redirected.html".to_string();

    assert!(matches!(
        request().process_response(Ok(invalid)),
        Err(HtmlSourceError::InvalidRedirectUrl(
            UrlValidationError::UnsupportedScheme
        ))
    ));
}
