use katana_linter::Violation;
use katana_linter::rules::domains::assets::IconsSyncOps;
use std::fs;
use tempfile::TempDir;

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("create fixture root");
        fs::create_dir_all(root.path().join("crates/katana-ui/src/icon")).expect("create fixture");
        fs::create_dir_all(root.path().join("assets/icons/dark/ui")).expect("create theme");
        fs::create_dir_all(root.path().join("assets/icons/light/ui")).expect("create theme");
        fs::create_dir_all(root.path().join("assets/icons/system")).expect("create system pack");
        Self { root }
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.root.path().join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create fixture parent");
        }
        fs::write(path, content).expect("write fixture");
    }
}

#[test]
fn icon_sync_reports_unregistered_missing_and_duplicate_icons() {
    let fixture = Fixture::new();
    fixture.write(
        "crates/katana-ui/src/icon/types.rs",
        "define_icons! {\n    Registered => \"ui/registered\",\n    Missing => \"ui/missing\"\n}\n",
    );
    fixture.write("assets/icons/dark/ui/registered.svg", "<svg>same</svg>");
    fixture.write("assets/icons/dark/ui/unregistered.svg", "<svg>same</svg>");
    fixture.write("assets/icons/system/system-only.svg", "<svg>same</svg>");

    let violations = IconsSyncOps::lint(fixture.root.path());
    assert_mixed_violations(&violations);
}

fn assert_mixed_violations(violations: &[Violation]) {
    assert_eq!(violations.len(), 5);
    assert!(
        violations
            .iter()
            .any(|v| v.message.contains("not registered"))
    );
    assert_eq!(
        violations
            .iter()
            .filter(|v| v.message.contains("missing from theme pack"))
            .count(),
        3
    );
    assert!(
        violations
            .iter()
            .any(|v| v.message.contains("Duplicate SVGs detected"))
    );
    assert!(
        violations
            .iter()
            .all(|violation| !violation.file.ends_with("system-only.svg"))
    );
}

#[test]
fn icon_sync_allows_whitelisted_duplicate_paths() {
    let fixture = Fixture::new();
    fixture.write(
        "crates/katana-ui/src/icon/types.rs",
        "define_icons! { Copy => \"ui/copy\" }\n",
    );
    fixture.write("assets/icons/dark/ui/copy.svg", "<svg>same</svg>");
    fixture.write("assets/icons/light/ui/copy.svg", "<svg>same</svg>");
    fixture.write("assets/icons/system/ui/copy.svg", "<svg>same</svg>");

    let violations = IconsSyncOps::lint(fixture.root.path());
    assert!(violations.is_empty());
}

#[test]
fn icon_sync_returns_no_violations_without_required_inputs() {
    let root = tempfile::tempdir().expect("create fixture root");
    assert!(IconsSyncOps::lint(root.path()).is_empty());
}
