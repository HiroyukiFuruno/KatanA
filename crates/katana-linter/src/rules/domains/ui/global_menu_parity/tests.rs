use super::GlobalMenuParityOps;
use std::path::Path;

fn write_menu(root: &Path, relative: &str, source: &str) -> std::io::Result<()> {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().expect("menu path has parent"))?;
    std::fs::write(path, source)
}

const GLOBAL: &str = "crates/katana-ui/src/views/app_frame/global_menu.rs";
const NATIVE: &str = "crates/katana-ui/src/native_menu/mod.rs";

#[test]
fn equal_menus_and_platform_exceptions_match() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    write_menu(
        root.path(),
        GLOBAL,
        "fn menu() { AppAction::Open; AppAction::Quit; }",
    )?;
    write_menu(
        root.path(),
        "crates/katana-ui/src/views/app_frame/global_menu_view.rs",
        "fn menu() { AppAction::View; }",
    )?;
    write_menu(
        root.path(),
        NATIVE,
        "fn menu() { AppAction::Open; AppAction::View; AppAction::None; }",
    )?;
    assert!(GlobalMenuParityOps::lint(root.path()).is_empty());
    Ok(())
}

#[test]
fn mismatch_reports_sorted_differences_at_both_sources() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    write_menu(
        root.path(),
        GLOBAL,
        "fn menu() { AppAction::Zulu; AppAction::Alpha; }",
    )?;
    write_menu(root.path(), NATIVE, "fn menu() { AppAction::Other; }")?;
    let violations = GlobalMenuParityOps::lint(root.path());
    assert_eq!(violations.len(), 2);
    assert_eq!(violations[0].file, root.path().join(GLOBAL));
    assert_eq!(violations[1].file, root.path().join(NATIVE));
    assert_eq!(violations[0].message, violations[1].message);
    assert!(violations[0].message.contains("[\"Alpha\", \"Zulu\"]"));
    assert!(violations[0].message.contains("[\"Other\"]"));
    Ok(())
}

#[test]
fn invalid_source_stops_the_check() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    write_menu(root.path(), GLOBAL, "not valid rust {")?;
    write_menu(root.path(), NATIVE, "fn menu() {}")?;
    assert!(GlobalMenuParityOps::lint(root.path()).is_empty());
    write_menu(root.path(), GLOBAL, "fn menu() {}")?;
    write_menu(root.path(), NATIVE, "not valid rust {")?;
    assert!(GlobalMenuParityOps::lint(root.path()).is_empty());
    Ok(())
}
