use std::ffi::{CString, c_char, c_int};
use std::io;
use std::path::Path;

unsafe extern "C" {
    fn katana_cloud_file_poll(path: *const c_char, limit: u64, request: bool) -> c_int;
}

pub struct Download {
    path: CString,
}

impl Download {
    /// # Errors
    /// メタデータを読めない場合や取得要求が拒否された場合に失敗する。
    pub fn request(path: &Path, limit: usize) -> io::Result<Option<Self>> {
        let path = CString::new(path.as_os_str().as_encoded_bytes())?;
        let download = Self { path };
        Ok(download.pending(limit, true)?.then_some(download))
    }

    /// # Errors
    /// 取得の途中でファイルが消えた場合や転送失敗時にエラーを返す。
    pub fn is_pending(&self) -> io::Result<bool> {
        self.pending(usize::MAX, false)
    }

    fn pending(&self, limit: usize, request: bool) -> io::Result<bool> {
        /* SAFETY: 終端付きのパスは呼び出し中有効であり、ネイティブ側に保持されない。 */
        let status = unsafe { katana_cloud_file_poll(self.path.as_ptr(), limit as u64, request) };
        download_status(status)
    }
}

fn download_status(status: c_int) -> io::Result<bool> {
    match status {
        0 => Ok(false),
        1 => Ok(true),
        2 => Err(io::Error::other("iCloud file download failed")),
        _ => Err(io::Error::from_raw_os_error(-status)),
    }
}

#[cfg(test)]
mod tests {
    use super::{Download, download_status};

    #[test]
    fn native_status_separates_waiting_from_transfer_failure() {
        assert!(download_status(1).expect("downloading"));
        assert!(
            download_status(2)
                .expect_err("provider")
                .to_string()
                .contains("iCloud")
        );
    }

    #[test]
    fn local_empty_files_are_not_download_requests() {
        let local = tempfile::NamedTempFile::new().expect("empty file");
        assert!(Download::request(local.path(), 0).expect("local").is_none());
        let path = local.path().to_owned();
        let download = Download {
            path: std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("path"),
        };
        assert!(!download.is_pending().expect("local file is ready"));
        drop(local);
        assert_eq!(
            download.is_pending().expect_err("gone").kind(),
            std::io::ErrorKind::NotFound
        );
        assert!(matches!(
            Download::request(&path, 0),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound
        ));
    }
}
