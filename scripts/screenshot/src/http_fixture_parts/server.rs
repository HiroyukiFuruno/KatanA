use crate::request::HttpServerFixture;
use anyhow::{Context, Result, bail, ensure};
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub struct FixtureHttpServer {
    base_url: String,
    address: SocketAddr,
    requests: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<std::io::Result<()>>>,
}

impl FixtureHttpServer {
    pub fn start(root: &Path, config: &HttpServerFixture) -> Result<Self> {
        ensure!(
            config.mount_prefix.starts_with('/') && config.mount_prefix.ends_with('/'),
            "fixture HTTP mount_prefix must start and end with '/': {}",
            config.mount_prefix
        );
        let root = root
            .canonicalize()
            .with_context(|| format!("fixture HTTP root is unavailable: {}", root.display()))?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&requests);
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let mount_prefix = config.mount_prefix.clone();
        let redirects = config.redirects.clone();
        let declared_lengths = config.declared_lengths.clone();
        let worker = std::thread::spawn(move || {
            serve(
                listener,
                &root,
                &mount_prefix,
                &redirects,
                &declared_lengths,
                &recorded,
                &worker_stop,
            )
        });
        Ok(Self {
            base_url: format!("http://{address}"),
            address,
            requests,
            stop,
            worker: Some(worker),
        })
    }

    pub fn url(&self, path: &str) -> Result<String> {
        ensure!(
            path.starts_with('/'),
            "fixture URL path must start with '/': {path}"
        );
        Ok(format!("{}{path}", self.base_url))
    }

    pub fn assert_requested(&self, expected: &[String]) -> Result<()> {
        let actual = self.requested_paths()?;
        let missing = missing_requests(expected, &actual);
        if !missing.is_empty() {
            bail!("fixture HTTP requests are missing {missing:?}; received {actual:?}");
        }
        println!("  fixture HTTP requests matched: {expected:?}");
        Ok(())
    }

    pub fn requested_paths(&self) -> Result<Vec<String>> {
        Ok(self
            .requests
            .lock()
            .map_err(|_| anyhow::anyhow!("fixture HTTP request log lock was poisoned"))?
            .clone())
    }
}

fn missing_requests(expected: &[String], actual: &[String]) -> Vec<String> {
    expected
        .iter()
        .filter(|path| !actual.contains(path))
        .cloned()
        .collect()
}

impl Drop for FixtureHttpServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let _ = TcpStream::connect(self.address);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn serve(
    listener: TcpListener,
    root: &Path,
    mount_prefix: &str,
    redirects: &std::collections::HashMap<String, String>,
    declared_lengths: &std::collections::HashMap<String, usize>,
    requests: &Mutex<Vec<String>>,
    stop: &AtomicBool,
) -> std::io::Result<()> {
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                if stop.load(Ordering::Acquire) {
                    break;
                }
                stream.set_nonblocking(false)?;
                if let Err(error) = serve_request(
                    &mut stream,
                    root,
                    mount_prefix,
                    redirects,
                    declared_lengths,
                    requests,
                ) {
                    match error.kind() {
                        std::io::ErrorKind::UnexpectedEof
                        | std::io::ErrorKind::InvalidData
                        | std::io::ErrorKind::TimedOut
                        | std::io::ErrorKind::WouldBlock
                        | std::io::ErrorKind::ConnectionReset
                        | std::io::ErrorKind::BrokenPipe => continue,
                        _ => return Err(error),
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
