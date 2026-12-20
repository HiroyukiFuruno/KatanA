use super::{UpdateDownloadOps, UpdateProgress};
#[test]
fn test_extract_update() {
    use std::io::Write;

    let temp_dir = tempfile::tempdir().unwrap();
    let zip_path = temp_dir.path().join("test.zip");
    let extract_dir = temp_dir.path().join("extracted");
    let file = std::fs::File::create(&zip_path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("hello.txt", options).unwrap();
    zip.write_all(b"Hello from ZIP").unwrap();
    zip.add_directory("somedir/", options).unwrap();
    zip.start_file("../outside.txt", options).unwrap();
    zip.write_all(b"Should be skipped").unwrap();
    zip.finish().unwrap();

    UpdateDownloadOps::extract_update(&zip_path, &extract_dir, |_| {}).unwrap();
    let extracted_file = extract_dir.join("hello.txt");
    assert!(extracted_file.exists());
    assert_eq!(std::fs::read(&extracted_file).unwrap(), b"Hello from ZIP");
    assert!(extract_dir.join("somedir").is_dir());
}
#[test]
fn zip_update_extracts_nested_files_without_directory_traversal() {
    use std::io::Write;

    let directory = tempfile::tempdir().unwrap();
    let archive_path = directory.path().join("update.zip");
    let output = directory.path().join("application");
    let mut archive = zip::ZipWriter::new(std::fs::File::create(&archive_path).unwrap());
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for entry in ["nested/application.txt", "../outside.txt"] {
        archive.start_file(entry, options).unwrap();
        archive.write_all(b"verified update bytes").unwrap();
    }
    archive.finish().unwrap();

    UpdateDownloadOps::extract_update(&archive_path, &output, |_| {}).unwrap();
    assert_eq!(
        std::fs::read(output.join("nested/application.txt")).unwrap(),
        b"verified update bytes"
    );
    assert!(!directory.path().join("outside.txt").exists());
    assert!(!output.join("outside.txt").exists());
}

const EXECUTABLE_MODE: u32 = 0o755;
#[cfg(unix)]
const UNIX_PERMISSION_MASK: u32 = 0o777;
#[cfg(unix)]
const UNIX_MODE_MASK: u32 = 0o7777;
#[cfg(unix)]
const CENTRAL_DIRECTORY_EXTERNAL_ATTRIBUTES_OFFSET: usize = 38;
#[cfg(unix)]
const CENTRAL_DIRECTORY_MODE_SHIFT: u32 = 16;

fn create_archive(
    directory: &tempfile::TempDir,
    method: zip::CompressionMethod,
) -> std::path::PathBuf {
    use std::io::Write;

    let archive_path = directory.path().join("update.zip");
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(method)
        .unix_permissions(EXECUTABLE_MODE);
    let mut archive = zip::ZipWriter::new(std::fs::File::create(&archive_path).unwrap());
    archive.add_directory("nested/", options).unwrap();
    archive.start_file("nested/application", options).unwrap();
    archive.write_all(b"verified update bytes").unwrap();
    archive.finish().unwrap();
    archive_path
}

fn assert_extracted(directory: &tempfile::TempDir, archive_path: &std::path::Path) {
    /* WHY: 対応する圧縮方式で展開後のbytes・権限・完了通知を同時に守る。 */
    let output = directory.path().join("application");
    let mut progress = Vec::new();
    UpdateDownloadOps::extract_update(archive_path, &output, |event| progress.push(event)).unwrap();

    assert_eq!(
        std::fs::read(output.join("nested/application")).unwrap(),
        b"verified update bytes"
    );
    assert!(matches!(
        progress.last(),
        Some(UpdateProgress::Extracting {
            current: 2,
            total: 2
        })
    ));
    #[cfg(unix)]
    assert_permissions(&output.join("nested/application"));
}

#[cfg(unix)]
fn assert_permissions(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        path.metadata().unwrap().permissions().mode() & UNIX_PERMISSION_MASK,
        EXECUTABLE_MODE
    );
}

fn assert_archive_extracts(method: zip::CompressionMethod) {
    let directory = tempfile::tempdir().unwrap();
    let archive_path = create_archive(&directory, method);
    assert_archive_method(&archive_path, method);
    assert_extracted(&directory, &archive_path);
}

fn assert_archive_method(path: &std::path::Path, expected: zip::CompressionMethod) {
    let file = std::fs::File::open(path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    assert_eq!(
        archive.by_name("nested/application").unwrap().compression(),
        expected
    );
}

#[test]
fn deflated_archive_preserves_nested_bytes_and_progress() {
    assert_archive_extracts(zip::CompressionMethod::Deflated);
}

#[test]
fn xz_archive_preserves_nested_bytes_and_progress() {
    assert_archive_extracts(zip::CompressionMethod::Xz);
}

mod permissions;
