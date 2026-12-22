#[test]
fn cached_file_from_response_success() {
    let response = ehttp::Response {
        url: "https://example.com/img.svg".to_string(),
        ok: true,
        status: 200,
        status_text: "OK".to_string(),
        headers: ehttp::Headers::new(&[("content-type", "image/svg+xml")]),
        bytes: b"<svg></svg>".to_vec(),
    };
    let file = CachedFile::from_response("https://example.com/img.svg", response)
        .expect("should succeed for ok response");
    assert_eq!(&*file.bytes, b"<svg></svg>");
    assert_eq!(file.mime.as_deref(), Some("image/svg+xml"));
}

#[test]
fn cached_file_from_response_error_with_text() {
    let response = ehttp::Response {
        url: "https://example.com/img.svg".to_string(),
        ok: false,
        status: 404,
        status_text: "Not Found".to_string(),
        headers: ehttp::Headers::default(),
        bytes: b"page not found".to_vec(),
    };
    let result = CachedFile::from_response("https://example.com/img.svg", response);
    match result {
        Err(err) => {
            assert!(err.to_string().contains("404"));
            assert!(err.contains("page not found"));
        }
        Ok(_) => panic!("should fail for non-ok response"),
    }
}

#[test]
fn cached_file_from_response_error_without_text() {
    let response = ehttp::Response {
        url: "https://example.com/img.svg".to_string(),
        ok: false,
        status: 500,
        status_text: "Internal Server Error".to_string(),
        headers: ehttp::Headers::default(),
        bytes: vec![0xFF, 0xFE],
    };
    let result = CachedFile::from_response("https://example.com/img.svg", response);
    match result {
        Err(err) => assert!(err.contains("500")),
        Ok(_) => panic!("should fail for non-ok response"),
    }
}

#[test]
fn entry_to_bytes_result_ready_ok() {
    let file = sample_file();
    let entry: crate::http_cache_loader::types::Entry = Poll::Ready(Ok(file.clone()));
    let result = HttpCacheFetchOps::entry_to_bytes_result(entry).expect("should be ok");
    match result {
        BytesPoll::Ready { bytes, mime, .. } => {
            assert_eq!(bytes.as_ref(), &*file.bytes);
            assert_eq!(mime, file.mime);
        }
        _ => panic!("expected Ready"),
    }
}

#[test]
fn entry_to_bytes_result_ready_err() {
    let entry: crate::http_cache_loader::types::Entry =
        Poll::Ready(Err("load failed".to_string()));
    let result = HttpCacheFetchOps::entry_to_bytes_result(entry);
    assert!(result.is_err());
}

#[test]
fn entry_to_bytes_result_pending() {
    let entry: crate::http_cache_loader::types::Entry = Poll::Pending;
    let result =
        HttpCacheFetchOps::entry_to_bytes_result(entry).expect("Pending is not an error");
    assert!(matches!(result, BytesPoll::Pending { .. }));
}
