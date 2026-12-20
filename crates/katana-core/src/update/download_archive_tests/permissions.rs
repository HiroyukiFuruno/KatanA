use super::*;

#[cfg(unix)]
#[test]
fn zip_archive_strips_privileged_permission_bits() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let archive_path = create_privileged_archive(&directory);
    patch_central_directory_mode(&archive_path, 0o1006755);
    let mut patched_archive =
        zip::ZipArchive::new(std::fs::File::open(&archive_path).unwrap()).unwrap();
    let patched_entry = patched_archive.by_name("application").unwrap();
    assert_eq!(patched_entry.external_attributes(), 0o1006755 << 16);
    assert_eq!(patched_entry.unix_mode(), Some(EXECUTABLE_MODE));

    let output = directory.path().join("application");
    UpdateDownloadOps::extract_update(&archive_path, &output, |_| {}).unwrap();

    assert_eq!(
        output
            .join("application")
            .metadata()
            .unwrap()
            .permissions()
            .mode()
            & UNIX_MODE_MASK,
        EXECUTABLE_MODE
    );
}

#[cfg(unix)]
fn create_privileged_archive(directory: &tempfile::TempDir) -> std::path::PathBuf {
    use std::io::Write;
    let archive_path = directory.path().join("privileged.zip");
    let options = zip::write::SimpleFileOptions::default().unix_permissions(EXECUTABLE_MODE);
    let mut archive = zip::ZipWriter::new(std::fs::File::create(&archive_path).unwrap());
    archive.start_file("application", options).unwrap();
    archive.write_all(b"verified update bytes").unwrap();
    archive.finish().unwrap();
    archive_path
}

#[test]
fn zip_archive_rejects_symlink_entries() {
    let directory = tempfile::tempdir().unwrap();
    let archive_path = directory.path().join("symlink.zip");
    let options = zip::write::SimpleFileOptions::default();
    let mut archive = zip::ZipWriter::new(std::fs::File::create(&archive_path).unwrap());
    archive
        .add_symlink("application", "../outside", options)
        .unwrap();
    archive.finish().unwrap();

    let output = directory.path().join("application");
    assert!(UpdateDownloadOps::extract_update(&archive_path, &output, |_| {}).is_err());
    assert!(!output.exists());
}

#[cfg(unix)]
fn patch_central_directory_mode(path: &std::path::Path, mode: u32) {
    const CENTRAL_DIRECTORY_SIGNATURE: &[u8; 4] = b"PK\x01\x02";
    let mut bytes = std::fs::read(path).unwrap();
    let signature_offset = bytes
        .windows(CENTRAL_DIRECTORY_SIGNATURE.len())
        .position(|window| window == CENTRAL_DIRECTORY_SIGNATURE)
        .unwrap();
    let attributes_offset = signature_offset + CENTRAL_DIRECTORY_EXTERNAL_ATTRIBUTES_OFFSET;
    assert!(attributes_offset + std::mem::size_of::<u32>() <= bytes.len());
    bytes[attributes_offset..attributes_offset + std::mem::size_of::<u32>()]
        .copy_from_slice(&(mode << CENTRAL_DIRECTORY_MODE_SHIFT).to_le_bytes());
    std::fs::write(path, bytes).unwrap();
}
#[cfg(unix)]
#[test]
fn zip_archive_rejects_preexisting_symlink_output_directory() {
    use std::io::Write;
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let archive_path = directory.path().join("nested.zip");
    let outside = directory.path().join("outside");
    std::fs::create_dir(&outside).unwrap();
    let output = directory.path().join("application");
    std::fs::create_dir(&output).unwrap();
    symlink(&outside, output.join("nested")).unwrap();

    let options = zip::write::SimpleFileOptions::default();
    let mut archive = zip::ZipWriter::new(std::fs::File::create(&archive_path).unwrap());
    archive.start_file("nested/application", options).unwrap();
    archive.write_all(b"must not escape").unwrap();
    archive.finish().unwrap();

    assert!(UpdateDownloadOps::extract_update(&archive_path, &output, |_| {}).is_err());
    assert!(!outside.join("application").exists());
}
#[cfg(unix)]
#[test]
fn zip_archive_rejects_preexisting_final_symlink() {
    use std::io::Write;
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let archive_path = directory.path().join("final-symlink.zip");
    let outside = directory.path().join("outside");
    std::fs::write(&outside, b"must remain unchanged").unwrap();
    let output = directory.path().join("application");
    std::fs::create_dir(&output).unwrap();
    symlink(&outside, output.join("application")).unwrap();

    let options = zip::write::SimpleFileOptions::default();
    let mut archive = zip::ZipWriter::new(std::fs::File::create(&archive_path).unwrap());
    archive.start_file("application", options).unwrap();
    archive.write_all(b"must not overwrite").unwrap();
    archive.finish().unwrap();

    assert!(UpdateDownloadOps::extract_update(&archive_path, &output, |_| {}).is_err());
    assert_eq!(std::fs::read(&outside).unwrap(), b"must remain unchanged");
}

#[cfg(unix)]
#[test]
fn zip_archive_rejects_dangling_symlink_root() {
    use std::io::Write;
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let archive_path = directory.path().join("dangling-root.zip");
    let output = directory.path().join("application");
    symlink(directory.path().join("missing"), &output).unwrap();

    let options = zip::write::SimpleFileOptions::default();
    let mut archive = zip::ZipWriter::new(std::fs::File::create(&archive_path).unwrap());
    archive.start_file("nested/application", options).unwrap();
    archive.write_all(b"must not escape").unwrap();
    archive.finish().unwrap();

    assert!(UpdateDownloadOps::extract_update(&archive_path, &output, |_| {}).is_err());
}
