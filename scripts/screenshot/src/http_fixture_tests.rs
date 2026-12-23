use super::{FixtureHttpServer, content_type, resolve_file};
use crate::request::HttpServerFixture;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;

#[test]
fn fixture_paths_stay_inside_the_mounted_workspace() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    std::fs::write(root.path().join("index.html"), "<!doctype html>")?;
    let canonical_root = root.path().canonicalize()?;

    assert_eq!(
        resolve_file(&canonical_root, "/app/", "/app/index.html")?,
        canonical_root.join("index.html")
    );
    assert!(resolve_file(&canonical_root, "/app/", "/outside.html").is_err());
    assert!(resolve_file(&canonical_root, "/app/", "/app/../index.html").is_err());
    assert_eq!(
        content_type(Path::new("page.css")),
        "text/css; charset=utf-8"
    );
    Ok(())
}

#[test]
fn fixture_server_reports_supported_document_mime_types() {
    assert_eq!(content_type(Path::new("sample.pdf")), "application/pdf");
    assert_eq!(
        content_type(Path::new("sample.docx")),
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
    );
    assert_eq!(
        content_type(Path::new("sample.xlsx")),
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    );
    assert_eq!(
        content_type(Path::new("sample.pptx")),
        "application/vnd.openxmlformats-officedocument.presentationml.presentation"
    );
}

#[test]
fn disconnected_client_does_not_stop_following_fixture_requests()
-> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    std::fs::write(root.path().join("index.html"), "<!doctype html>")?;
    let server = FixtureHttpServer::start(
        root.path(),
        &HttpServerFixture {
            mount_prefix: "/app/".to_string(),
            redirects: HashMap::new(),
            declared_lengths: HashMap::new(),
        },
    )?;

    drop(TcpStream::connect(server.address)?);
    let mut client = TcpStream::connect(server.address)?;
    client.write_all(b"GET /app/index.html HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
    let mut response = String::new();
    client.read_to_string(&mut response)?;

    assert!(response.starts_with("HTTP/1.1 200 OK"));
    server.assert_requested(&["/app/index.html".to_string()])?;
    Ok(())
}

#[test]
fn fixture_server_can_declare_an_oversized_body_without_allocating_it()
-> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let server = FixtureHttpServer::start(
        root.path(),
        &HttpServerFixture {
            mount_prefix: "/app/".to_owned(),
            redirects: HashMap::new(),
            declared_lengths: HashMap::from([("/oversized.pdf".to_owned(), 268_435_457)]),
        },
    )?;
    let mut client = TcpStream::connect(server.address)?;
    client.write_all(b"GET /oversized.pdf HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
    let mut response = String::new();
    client.read_to_string(&mut response)?;

    assert!(response.contains("Content-Type: application/pdf"));
    assert!(response.contains("Content-Length: 268435457"));
    assert!(response.ends_with("\r\n\r\n"));
    Ok(())
}
