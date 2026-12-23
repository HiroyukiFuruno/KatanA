use super::cancellable_read::ReadCancellation;
use std::fs::File;
use std::io;
use std::path::Path;
#[cfg(any(target_os = "macos", test))]
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(120);
#[cfg(any(target_os = "macos", test))]
const DOWNLOAD_POLL_INTERVAL: Duration = Duration::from_millis(80);

pub(super) fn open(
    path: &Path,
    limit: usize,
    cancellation: &ReadCancellation<impl Fn() -> bool>,
) -> io::Result<File> {
    /* WHY: iCloud の未取得ファイルは正常に開けても EOF を返すことがある。 */
    #[cfg(target_os = "macos")]
    if let Some(download) = katana_platform::cloud_file::Download::request(path, limit)? {
        return open_when_downloaded(path, cancellation, DOWNLOAD_TIMEOUT, || {
            download.is_pending()
        });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (limit, cancellation);
    File::open(path)
}

#[cfg(any(target_os = "macos", test))]
fn open_when_downloaded(
    path: &Path,
    cancellation: &ReadCancellation<impl Fn() -> bool>,
    timeout: Duration,
    pending: impl FnMut() -> io::Result<bool>,
) -> io::Result<File> {
    wait_for_download(cancellation, timeout, pending)?;
    File::open(path)
}

#[cfg(any(target_os = "macos", test))]
fn wait_for_download(
    cancellation: &ReadCancellation<impl Fn() -> bool>,
    timeout: Duration,
    mut pending: impl FnMut() -> io::Result<bool>,
) -> io::Result<()> {
    let started = Instant::now();
    loop {
        cancellation.check()?;
        if !pending()? {
            return cancellation.check();
        }
        let remaining = timeout.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "iCloud file download timed out",
            ));
        }
        std::thread::sleep(remaining.min(DOWNLOAD_POLL_INTERVAL));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn cancellation_while_downloading_stops_polling() {
        let cancelled = Cell::new(false);
        let token = ReadCancellation::new(|| cancelled.get());
        let error = wait_for_download(&token, Duration::from_secs(1), || {
            assert!(!cancelled.replace(true));
            Ok(true)
        })
        .expect_err("cancelled");
        assert!(error.to_string().contains("cancelled"));
    }

    #[test]
    fn timeout_and_provider_errors_do_not_become_empty_content() {
        let token = ReadCancellation::new(|| false);
        let result = wait_for_download(&token, Duration::ZERO, || Ok(true));
        assert_eq!(result.expect_err("timeout").kind(), io::ErrorKind::TimedOut);
        let result = wait_for_download(&token, Duration::ZERO, || {
            Err(io::ErrorKind::NotFound.into())
        });
        assert_eq!(result.expect_err("removed").kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn replacing_an_empty_placeholder_uses_the_downloaded_file_handle() {
        use std::io::Read;
        let directory = tempfile::tempdir().expect("temporary workspace");
        let path = directory.path().join("pending.png");
        std::fs::write(&path, []).expect("empty placeholder");
        let png = include_bytes!("../../../../assets/icon.iconset/icon_256x256.png");
        let token = ReadCancellation::new(|| false);
        let mut started = false;
        let mut file = open_when_downloaded(&path, &token, Duration::from_secs(2), || {
            if !started {
                started = true;
                return Ok(true);
            }
            std::fs::remove_file(&path)?;
            std::fs::write(&path, png)?;
            Ok(false)
        })
        .expect("open after download");
        let mut data = Vec::new();
        file.read_to_end(&mut data).expect("read");
        assert_eq!(data.len(), png.len());
        assert!(data == png.as_slice());
    }
}
