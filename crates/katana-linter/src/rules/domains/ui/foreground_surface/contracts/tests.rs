use super::{REQUIREMENTS, SHELL_PATH, SOURCE_PATHS};
use crate::rules::domains::ui::foreground_surface::ForegroundSurfaceOps;
use std::path::Path;

fn write_fixture(root: &Path) -> std::io::Result<()> {
    for source_path in SOURCE_PATHS {
        let path = root.join(source_path);
        std::fs::create_dir_all(path.parent().expect("fixture path has parent"))?;
        let tokens = REQUIREMENTS
            .iter()
            .filter(|requirement| requirement.source_path == *source_path)
            .map(|requirement| requirement.token)
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(path, tokens)?;
    }
    std::fs::write(
        root.join("crates/katana-ui/src/new_window.rs"),
        "egui::Window::new",
    )
}

#[test]
fn missing_required_source_skips_contracts_and_scan() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    write_fixture(root.path())?;
    std::fs::remove_file(root.path().join(SHELL_PATH))?;
    assert!(ForegroundSurfaceOps::lint(root.path()).is_empty());
    Ok(())
}

#[test]
fn contract_violations_keep_order_and_scan_still_runs() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    write_fixture(root.path())?;
    std::fs::write(root.path().join(SHELL_PATH), "")?;
    let violations = ForegroundSurfaceOps::lint(root.path());
    assert_eq!(violations.len(), 4);
    for (violation, requirement) in violations.iter().zip(REQUIREMENTS.iter().take(3)) {
        assert_eq!(violation.file, root.path().join(SHELL_PATH));
        assert_eq!(violation.message, requirement.message);
    }
    assert!(violations[3].file.ends_with("new_window.rs"));
    Ok(())
}
