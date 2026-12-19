use super::UpdateDownloadOps;

const REQUEST_BUFFER_SIZE: usize = 1024;

#[test]
fn test_download_update() {
    let proxy_env = crate::update::proxy_env_test::ProxyEnvGuard::capture();
    proxy_env.clear_proxy_env();
    let url = start_mock_update_server();
    let temp_dir = tempfile::tempdir().unwrap();
    let dest = temp_dir.path().join("update.zip");
    UpdateDownloadOps::download_update(&url, &dest, |_| {}).unwrap();
    assert!(dest.exists());
    assert_eq!(std::fs::read(&dest).unwrap(), b"mock zip payload");
}

fn start_mock_update_server() -> String {
    use std::io::Write;
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!(
        "http://127.0.0.1:{}/update.zip",
        listener.local_addr().unwrap().port()
    );
    thread::spawn(move || {
        use std::io::Read;
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut buf = [0; REQUEST_BUFFER_SIZE];
        let _ = stream.read(&mut buf);
        let body = b"mock zip payload";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.write_all(body);
    });
    url
}
