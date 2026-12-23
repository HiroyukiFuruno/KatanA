use crate::update::proxy_env_test::ProxyEnvGuard;
use std::io::{Read, Write};
use std::net::TcpListener;

const REQUEST_BUFFER_SIZE: usize = 1024;
const REQUESTS_WITH_REDIRECT: usize = 3;

#[path = "release_direct_tests.rs"]
mod direct;
#[path = "release_fallback_tests.rs"]
mod fallback;

fn reserved_loopback_address() -> String {
    /* WHY: Bind a TCP listener to grab a free port, then immediately drop it so
     * subsequent connects deterministically receive RST → ConnectionRefused.
     * `127.0.0.1:1` is sometimes occupied by a local service or filtered by the OS,
     * so picking a verified-unused port avoids platform-specific test flakes. */
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    address.to_string()
}

fn spawn_release_server(payload: &'static str) -> String {
    spawn_release_server_with_status("HTTP/1.1 200 OK", payload)
}

fn spawn_release_server_with_status(status_line: &'static str, payload: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0; REQUEST_BUFFER_SIZE];
        let _ = stream.read(&mut request);
        let response = format!(
            "{status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        stream.write_all(response.as_bytes()).unwrap();
    });
    format!("http://{address}/latest")
}

fn spawn_rate_limited_release_server(status: &'static str) -> (String, String) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let redirect_origin = origin.clone();
    std::thread::spawn(move || {
        for _ in 0..REQUESTS_WITH_REDIRECT {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; REQUEST_BUFFER_SIZE];
            let size = stream.read(&mut request).unwrap();
            let request = String::from_utf8_lossy(&request[..size]);
            let path = request.split_whitespace().nth(1).unwrap();
            let response = rate_limited_server_response(path, &redirect_origin, status);
            stream.write_all(response.as_bytes()).unwrap();
        }
    });
    (
        format!("{origin}/api/latest"),
        format!("{origin}/releases/latest"),
    )
}

fn rate_limited_server_response(path: &str, origin: &str, status: &str) -> String {
    match path {
        "/api/latest" => http_response(status, "{}", None),
        "/releases/latest" => http_response(
            "302 Found",
            "",
            Some(&format!("{origin}/releases/tag/v9.9.9")),
        ),
        "/releases/tag/v9.9.9" => http_response("200 OK", "release", None),
        _ => http_response("404 Not Found", "not found", None),
    }
}

fn http_response(status: &str, body: &str, location: Option<&str>) -> String {
    let location = location
        .map(|url| format!("Location: {url}\r\n"))
        .unwrap_or_default();
    format!(
        "HTTP/1.1 {status}\r\n{location}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn server_origin(url: &str) -> &str {
    url.strip_suffix("/api/latest").unwrap()
}
