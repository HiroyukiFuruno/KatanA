use super::{Error, ErrorKind, assert_error_preserved};
use std::collections::HashSet;
use std::path::PathBuf;

pub(super) fn assert_non_not_found_errors_remain(watched_dirs: &HashSet<PathBuf>) {
    assert_error_preserved(
        Error::io(std::io::Error::from(std::io::ErrorKind::PermissionDenied)),
        watched_dirs,
        |kind| is_io_error(kind, std::io::ErrorKind::PermissionDenied),
        &[],
    );
    assert_error_preserved(
        Error::io(std::io::Error::from(std::io::ErrorKind::Other)),
        watched_dirs,
        |kind| is_io_error(kind, std::io::ErrorKind::Other),
        &[],
    );
    assert_error_preserved(
        Error::generic("opaque backend error"),
        watched_dirs,
        |kind| matches!(kind, ErrorKind::Generic(message) if message == "opaque backend error"),
        &[],
    );
    assert_error_preserved(
        Error::path_not_found(),
        watched_dirs,
        |kind| matches!(kind, ErrorKind::PathNotFound),
        &[],
    );
}

fn is_io_error(kind: &ErrorKind, expected: std::io::ErrorKind) -> bool {
    matches!(kind, ErrorKind::Io(io) if io.kind() == expected)
}
