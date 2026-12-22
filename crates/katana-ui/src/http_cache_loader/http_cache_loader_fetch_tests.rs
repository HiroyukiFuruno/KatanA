#[test]
fn process_fetch_response_success_persists_to_disk() {
    let tmp = TempDir::new().expect("tempdir");
    let uri = "https://example.com/badge.svg";
    let response = Ok(ehttp::Response {
        url: uri.to_string(),
        ok: true,
        status: 200,
        status_text: "OK".to_string(),
        headers: ehttp::Headers::new(&[("content-type", "image/svg+xml")]),
        bytes: b"<svg></svg>".to_vec(),
    });

    let result = HttpCacheFetchOps::process_fetch_response(uri, tmp.path(), response);
    assert!(result.is_ok());
    let file = result.unwrap();
    assert_eq!(&*file.bytes, b"<svg></svg>");

    let key = HttpCacheDiskOps::cache_key(uri);
    let body_path = tmp.path().join(format!("{key}.{CACHE_BODY_EXTENSION}"));
    assert!(body_path.exists());
}

#[test]
fn process_fetch_response_error_response() {
    let tmp = TempDir::new().expect("tempdir");
    let uri = "https://example.com/404.svg";
    let response = Ok(ehttp::Response {
        url: uri.to_string(),
        ok: false,
        status: 404,
        status_text: "Not Found".to_string(),
        headers: ehttp::Headers::default(),
        bytes: b"not found".to_vec(),
    });

    let result = HttpCacheFetchOps::process_fetch_response(uri, tmp.path(), response);
    match result {
        Err(err) => {
            let err: String = err;
            assert!(err.contains("404"));
        }
        Ok(_) => panic!("expected error"),
    }
}

#[test]
fn process_fetch_response_network_error() {
    let tmp = TempDir::new().expect("tempdir");
    let uri = "https://example.com/unreachable.svg";
    let response: ehttp::Result<ehttp::Response> = Err("connection refused".to_string());

    let result = HttpCacheFetchOps::process_fetch_response(uri, tmp.path(), response);
    match result {
        Err(err) => {
            let err: String = err;
            assert!(err.contains(uri));
        }
        Ok(_) => panic!("expected error"),
    }
}
