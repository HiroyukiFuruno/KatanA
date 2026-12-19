use super::{OsString, fs};
use std::path::Path;
pub(super) fn directory(directory: &Path) -> Result<(), String> {
    if !directory.is_absolute() {
        return Err("receipt directory must be absolute".to_owned());
    }
    let metadata = fs::symlink_metadata(directory)
        .map_err(|error| format!("receipt directory metadata failed: {error}"))?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err("receipt directory must be an existing non-symlink directory".to_owned());
    }
    Ok(())
}
pub(super) fn run_id(run_id: OsString) -> Result<String, String> {
    let run_id = run_id
        .into_string()
        .map_err(|_| "receipt run ID must be ASCII".to_owned())?;
    const MAX_RUN_ID_BYTES: usize = 64;
    if run_id.is_empty()
        || run_id.len() > MAX_RUN_ID_BYTES
        || !run_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        return Err(
            "receipt run ID must be 1-64 ASCII letters, digits, dot, dash, or underscore"
                .to_owned(),
        );
    }
    Ok(run_id)
}
