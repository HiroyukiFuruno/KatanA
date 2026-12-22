fn serve_request(
    stream: &mut TcpStream,
    root: &Path,
    mount_prefix: &str,
    redirects: &std::collections::HashMap<String, String>,
    declared_lengths: &std::collections::HashMap<String, usize>,
    requests: &Mutex<Vec<String>>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let path = request_path(stream)?;
    requests
        .lock()
        .map_err(|_| std::io::Error::other("fixture HTTP request log lock was poisoned"))?
        .push(path.clone());
    if let Some(location) = redirects.get(&path) {
        return write_response(stream, "302 Found", &[('L', location)], b"");
    }
    if let Some(length) = declared_lengths.get(&path) {
        return write_declared_length_response(stream, &path, *length);
    }
    match resolve_file(root, mount_prefix, &path) {
        Ok(path) => {
            let body = std::fs::read(&path)?;
            let content_type = content_type(&path);
            write_response(stream, "200 OK", &[('C', content_type)], &body)
        }
        Err(_) => write_response(stream, "404 Not Found", &[], b"not found"),
    }
}

fn write_declared_length_response(
    stream: &mut TcpStream,
    path: &str,
    length: usize,
) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n",
        content_type(Path::new(path))
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    stream.shutdown(Shutdown::Write)
}

fn request_path(stream: &mut TcpStream) -> std::io::Result<String> {
    let mut request = [0_u8; 8192];
    let length = stream.read(&mut request)?;
    if length == 0 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "fixture HTTP client disconnected before sending a request",
        ));
    }
    let text = std::str::from_utf8(&request[..length])
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    let raw = text.split_ascii_whitespace().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "fixture HTTP request path is missing",
        )
    })?;
    Ok(raw.split('?').next().unwrap_or(raw).to_string())
}

fn resolve_file(root: &Path, mount_prefix: &str, request_path: &str) -> Result<PathBuf> {
    let relative = request_path
        .strip_prefix(mount_prefix)
        .context("request is outside fixture HTTP mount")?;
    ensure!(
        !relative.is_empty(),
        "fixture HTTP request has no file path"
    );
    let relative_path = Path::new(relative);
    ensure!(
        relative_path
            .components()
            .all(|component| matches!(component, Component::Normal(_))),
        "fixture HTTP request contains an unsafe path"
    );
    let resolved = root.join(relative_path).canonicalize()?;
    ensure!(
        resolved.starts_with(root),
        "fixture HTTP request escaped its root"
    );
    ensure!(resolved.is_file(), "fixture HTTP request is not a file");
    Ok(resolved)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("pdf") => "application/pdf",
        Some("docx") => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        Some("xlsx") => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        Some("pptx") => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "application/octet-stream",
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    headers: &[(char, &str)],
    body: &[u8],
) -> std::io::Result<()> {
    let mut response = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (kind, value) in headers {
        let name = match kind {
            'L' => "Location",
            'C' => "Content-Type",
            _ => continue,
        };
        response.push_str(&format!("{name}: {value}\r\n"));
    }
    response.push_str("\r\n");
    stream.write_all(response.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    stream.shutdown(Shutdown::Write)
}
