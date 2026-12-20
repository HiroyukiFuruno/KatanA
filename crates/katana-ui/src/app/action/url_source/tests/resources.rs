use super::*;

#[test]
fn rapid_html_url_fetches_are_queued_and_processed_in_order() -> TestResult {
    let (url, server) = html_server_with_staggered_response()?;
    let ctx = egui::Context::default();
    let mut app = app();
    let first_url = format!("{url}/first");
    let second_url = format!("{url}/second");

    app.handle_open_url(&ctx, first_url.clone());
    app.handle_open_url(&ctx, second_url.clone());
    wait_for_all_url_loads(&mut app, &ctx)?;

    let second_path = remote_document_path(&second_url, "html");
    let active = app.state.active_path();
    assert_eq!(active.as_ref(), Some(&second_path));
    assert_eq!(app.state.url_tab.tabs.len(), 2);
    let history: Vec<_> = app
        .state
        .url_tab
        .history
        .iter()
        .map(|entry| entry.as_str())
        .collect();
    assert_eq!(history, vec![second_url.as_str(), first_url.as_str()]);

    server.join().map_err(|_| "HTML server panicked")??;
    Ok(())
}

#[test]
fn loopback_html_resources_are_requested_for_html_page() -> TestResult {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let (url, request_log, server) = html_server_with_resource_requests()?;
    let ctx = egui::Context::default();
    let mut app = app();

    app.handle_open_url(&ctx, format!("{url}/page"));
    wait_for_all_url_loads(&mut app, &ctx)?;
    start_pending_browser_sessions(&mut app)?;

    assert_active_origin(&app, &url)?;

    wait_for_logged_requests(
        std::time::Duration::from_secs(2),
        &request_log,
        &[
            "/page",
            "/assets/style.css",
            "/assets/app.js",
            "/assets/logo.png",
        ],
    )?;

    server.join().map_err(|_| "HTML server panicked")??;
    Ok(())
}

fn assert_active_origin(app: &KatanaApp, url: &str) -> TestResult {
    let active = app.state.active_path().unwrap();
    let source = app
        .state
        .url_tab
        .source_for_document(&active)
        .ok_or("source missing")?;
    assert_eq!(source.origin, format!("{url}/page"));
    Ok(())
}
fn html_server_with_resource_requests() -> TestResult<LoggedTestServer> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}", listener.local_addr()?);
    let request_log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let server_log = request_log.clone();
    let server = thread::spawn(move || serve_html_with_resources(listener, server_log));
    Ok((url, request_log, server))
}

fn serve_html_with_resources(
    listener: TcpListener,
    request_log: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
) -> std::io::Result<()> {
    listener.set_nonblocking(true)?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let mut request_count = 0usize;
    while request_count < 20 && std::time::Instant::now() < deadline {
        match listener.accept() {
            Ok((mut stream, _)) => {
                stream.set_nonblocking(false)?;
                request_count += 1;
                let path = read_logged_request(&mut stream, &request_log)?;

                let path = path.unwrap_or_else(|| "/".to_string());
                respond_to_request(&mut stream, &path)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn respond_to_request(stream: &mut TcpStream, path: &str) -> std::io::Result<()> {
    const HTML_TYPE: &str = "text/html; charset=utf-8";
    let (status, content_type, body) = match path {
        "/page" => (200, HTML_TYPE, resource_page()),
        "/next" => (200, HTML_TYPE, "<html><body>next</body></html>".to_owned()),
        "/assets/style.css" => (
            200,
            "text/css; charset=utf-8",
            "body { color: #111; }".to_owned(),
        ),
        "/assets/app.js" => (
            200,
            "application/javascript; charset=utf-8",
            "console.log('ok');".to_owned(),
        ),
        "/assets/logo.png" => return write_binary_response(stream, vec![0x89, 0x50, 0x4e, 0x47]),
        _ => (404, "text/plain; charset=utf-8", "not found".to_owned()),
    };
    write_html_response(stream, status, content_type, body.into_bytes())
}
fn resource_page() -> String {
    [
        "<html><body>",
        "<link rel=\"stylesheet\" href=\"/assets/style.css\">",
        "<script src=\"/assets/app.js\"></script>",
        "<img src=\"/assets/logo.png\" alt=\"logo\"/>",
        "<a href=\"/next\">next</a>",
        "</body></html>",
    ]
    .concat()
}
fn write_binary_response(stream: &mut TcpStream, body: Vec<u8>) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)
}
