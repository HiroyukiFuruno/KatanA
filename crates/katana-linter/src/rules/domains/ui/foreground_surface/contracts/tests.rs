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

const CONTRACT_CASES: &[(&str, &str)] = &[
    (
        "crates/katana-ui/src/shell/mod.rs",
        "Foreground surface detection must include slideshow mode.",
    ),
    (
        "crates/katana-ui/src/shell_ui/mod.rs",
        "InteractionFacade must refresh global hover blockers at the beginning of each frame.",
    ),
    (
        "crates/katana-ui/src/views/app_frame/central_content.rs",
        "Preview side panels must not render while slideshow mode is active.",
    ),
    (
        "crates/katana-ui/src/preview_pane/slideshow/modal.rs",
        "Slideshow overlay blocker must consume pointer events.",
    ),
    (
        "crates/katana-ui/src/preview_pane/slideshow/settings.rs",
        "Slideshow settings sidebar must use InteractionFacade to consume pointer events over the panel and tab.",
    ),
    (
        "crates/katana-ui/src/widgets/modal/ui.rs",
        "Katana Modal must register its window rect with InteractionFacade.",
    ),
];

#[test]
fn each_source_reports_its_fixed_contract() -> std::io::Result<()> {
    for &(path, message) in CONTRACT_CASES {
        let root = tempfile::tempdir()?;
        write_fixture(root.path())?;
        std::fs::write(root.path().join(path), "")?;
        let violations = ForegroundSurfaceOps::lint(root.path());
        assert_eq!(violations[0].file, root.path().join(path));
        assert_eq!(violations[0].message, message);
    }
    Ok(())
}
