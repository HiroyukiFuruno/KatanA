use super::super::extracted_file::ExtractedFileFallback;
use super::prepare_extracted_update;
#[cfg(unix)]
use crate::update::types::UpdateDownloadOps;
use std::path::Path;

#[cfg(unix)]
const EXECUTABLE_MODE: u32 = 0o755;

fn verify_worker_only_is_rejected(
    executable_name: &str,
    worker_name: &str,
    script: &'static str,
    fallback: ExtractedFileFallback,
) -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let worker = root.path().join(worker_name);
    std::fs::write(&worker, "worker")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&worker, std::fs::Permissions::from_mode(EXECUTABLE_MODE))?;
    }
    assert!(
        super::prepare_file_update(root.path(), executable_name, worker_name, script, fallback)
            .is_err()
    );
    let executable = root.path().join(executable_name);
    std::fs::write(&executable, "app")?;
    let (resolved, actual_script) =
        super::prepare_file_update(root.path(), executable_name, worker_name, script, fallback)?;
    assert_eq!(resolved, executable);
    assert_eq!(actual_script, script);
    Ok(())
}

#[test]
fn windows_worker_only_update_is_rejected() -> anyhow::Result<()> {
    verify_worker_only_is_rejected(
        "KatanA.exe",
        "kdv-office-worker.exe",
        "relauncher.ps1",
        ExtractedFileFallback::RegularFile,
    )
}

#[cfg(unix)]
#[test]
fn linux_worker_only_update_is_rejected() -> anyhow::Result<()> {
    verify_worker_only_is_rejected(
        "KatanA",
        "kdv-office-worker",
        "relauncher.sh",
        ExtractedFileFallback::ExecutableRegularFile,
    )
}

#[test]
fn empty_update_directory_is_rejected() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    assert!(prepare_extracted_update(root.path(), Path::new("KatanA")).is_err());
    Ok(())
}

#[cfg(unix)]
fn write_update_archive(archive_path: &Path, worker_path: &Path) -> anyhow::Result<()> {
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::io::Cursor;
    use tar::Builder;

    let archive_file = std::fs::File::create(archive_path)?;
    let encoder = GzEncoder::new(archive_file, Compression::default());
    let mut builder = Builder::new(encoder);

    let executable = b"application";
    let mut header = tar::Header::new_gnu();
    header.set_path("KatanA")?;
    header.set_size(executable.len() as u64);
    header.set_mode(EXECUTABLE_MODE);
    header.set_cksum();
    builder.append(&header, Cursor::new(executable))?;

    let mut worker_link = tar::Header::new_gnu();
    worker_link.set_entry_type(tar::EntryType::Symlink);
    worker_link.set_size(0);
    worker_link.set_path("kdv-office-worker")?;
    worker_link.set_link_name(worker_path)?;
    worker_link.set_cksum();
    builder.append(&worker_link, Cursor::new(Vec::<u8>::new()))?;
    builder.into_inner()?.finish()?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn unix_tar_worker_symlink_to_external_file_is_rejected() -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let archive_dir = tempfile::tempdir()?;
    let external_worker = tempfile::NamedTempFile::new()?;
    std::fs::write(external_worker.path(), "external worker")?;
    std::fs::set_permissions(
        external_worker.path(),
        std::fs::Permissions::from_mode(EXECUTABLE_MODE),
    )?;
    let archive_path = archive_dir.path().join("update.tar.gz");
    write_update_archive(&archive_path, external_worker.path())?;
    let extract_dir = archive_dir.path().join("extracted");
    std::fs::create_dir(&extract_dir)?;
    UpdateDownloadOps::extract_update(&archive_path, &extract_dir, |_| {})?;

    assert!(
        super::prepare_file_update(
            &extract_dir,
            "KatanA",
            "kdv-office-worker",
            "relauncher.sh",
            ExtractedFileFallback::ExecutableRegularFile,
        )
        .is_err()
    );
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn macos_update_requires_office_worker_in_application_bundle() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let app = root.path().join("KatanA Desktop.app");
    let contents = app.join("Contents");
    std::fs::create_dir_all(contents.join("MacOS"))?;
    std::fs::write(contents.join("Info.plist"), "fixture")?;
    let target = Path::new("/Applications/KatanA Desktop.app");

    let error = prepare_extracted_update(root.path(), target).unwrap_err();
    assert!(error.to_string().contains("kdv-office-worker"));
    std::fs::write(contents.join("MacOS/kdv-office-worker"), "fixture")?;
    let (resolved, script) = prepare_extracted_update(root.path(), target)?;
    assert_eq!(resolved, app);
    assert_eq!(script, "relauncher.sh");
    Ok(())
}
