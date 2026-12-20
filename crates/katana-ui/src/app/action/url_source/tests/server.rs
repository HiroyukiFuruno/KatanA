use super::*;

pub(super) fn html_server() -> TestResult<(String, thread::JoinHandle<std::io::Result<()>>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/document.html", listener.local_addr()?);
    let server = thread::spawn(move || serve_html(listener));
    Ok((url, server))
}

pub(super) fn html_server_with_staggered_response()
-> TestResult<(String, thread::JoinHandle<std::io::Result<()>>)> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}", listener.local_addr()?);
    let server = thread::spawn(move || serve_staggered_html(listener));
    Ok((url, server))
}

pub(super) fn html_server_with_redirect() -> TestResult<LoggedTestServer> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}", listener.local_addr()?);
    let request_log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let server_log = request_log.clone();
    let server = thread::spawn(move || serve_html_with_redirect(listener, server_log));
    Ok((url, request_log, server))
}

fn serve_staggered_html(listener: TcpListener) -> std::io::Result<()> {
    let html = |path: &str| match path {
        "/first" => "<html><body><p>first</p></body></html>",
        "/second" => "<html><body><p>second</p></body></html>",
        _ => "<html><body><p>late</p></body></html>",
    };
    for _ in 0..RESPONSE_COUNT {
        let (mut stream, _) = listener.accept()?;
        let mut request = [0; 1024];
        let read = stream.read(&mut request)?;
        let path = parse_request_path(&String::from_utf8_lossy(&request[..read]))
            .unwrap_or_else(|| "/".to_string());
        if path == "/first" {
            std::thread::sleep(Duration::from_millis(80));
        }
        write_html_response(
            &mut stream,
            200,
            "text/html; charset=utf-8",
            html(&path).as_bytes().to_vec(),
        )?;
    }
    Ok(())
}

fn serve_html_with_redirect(
    listener: TcpListener,
    request_log: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
) -> std::io::Result<()> {
    for _ in 0..2 {
        let (mut stream, _) = listener.accept()?;
        let path = read_logged_request(&mut stream, &request_log)?;
        match path.as_deref() {
            Some("/start") => {
                write!(
                    &mut stream,
                    "HTTP/1.1 302 Found\r\nLocation: /final\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                )?;
            }
            Some("/final") => {
                write_html_response(
                    &mut stream,
                    200,
                    "text/html; charset=utf-8",
                    "<html><body>final</body></html>".to_string().into_bytes(),
                )?;
            }
            _ => {
                write_html_response(
                    &mut stream,
                    404,
                    "text/plain; charset=utf-8",
                    b"not found".to_vec(),
                )?;
            }
        }
    }
    Ok(())
}

fn parse_request_path(request: &str) -> Option<String> {
    request
        .lines()
        .next()
        .and_then(|request_line| request_line.split_whitespace().nth(1).map(str::to_string))
        .map(|path| path.split('?').next().unwrap_or_default().to_string())
}

pub(super) fn read_logged_request(
    stream: &mut TcpStream,
    request_log: &RequestLog,
) -> std::io::Result<Option<String>> {
    let mut request = [0; 2048];
    let read = stream.read(&mut request)?;
    let path = parse_request_path(&String::from_utf8_lossy(&request[..read]));
    if let Some(path) = &path {
        request_log
            .lock()
            .expect("request log mutex poisoned")
            .push(path.clone());
    }
    Ok(path)
}

fn serve_html(listener: TcpListener) -> std::io::Result<()> {
    for _ in 0..RESPONSE_COUNT {
        let (mut stream, _) = listener.accept()?;
        let mut request = [0; 1024];
        let _request_bytes = stream.read(&mut request)?;
        write_html_response(
            &mut stream,
            200,
            "text/html; charset=utf-8",
            HTML.as_bytes().to_vec(),
        )?;
    }
    Ok(())
}

pub(super) fn write_html_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: Vec<u8>,
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status} OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)
}
