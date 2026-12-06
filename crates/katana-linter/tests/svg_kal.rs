use katana_linter::rules::domains::assets::SvgOps;
use tempfile::TempDir;

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self {
            root: tempfile::tempdir().expect("create fixture root"),
        }
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.root.path().join(relative);
        std::fs::create_dir_all(path.parent().expect("fixture parent")).expect("create parent");
        std::fs::write(path, content).expect("write fixture");
    }
}

#[test]
fn duplicate_svg_reports_each_file_in_the_same_pack() {
    let fixture = Fixture::new();
    fixture.write(
        "assets/icons/dark/ui/first.svg",
        "<svg width=\"1\">same</svg>",
    );
    fixture.write(
        "assets/icons/dark/ui/second.svg",
        "<svg width=\"2\">same</svg>",
    );

    let violations = SvgOps::lint_duplicate_svgs(fixture.root.path());

    assert_eq!(violations.len(), 2);
    assert!(violations.iter().all(|violation| {
        violation
            .message
            .contains("Duplicate SVG found in theme `dark`")
    }));
}

#[test]
fn duplicate_svg_does_not_cross_theme_pack_boundaries() {
    let fixture = Fixture::new();
    fixture.write("assets/icons/dark/ui/icon.svg", "<svg>same</svg>");
    fixture.write("assets/icons/light/ui/icon.svg", "<svg>same</svg>");

    assert!(SvgOps::lint_duplicate_svgs(fixture.root.path()).is_empty());
}

#[test]
fn duplicate_svg_allows_whitelisted_paths() {
    let fixture = Fixture::new();
    fixture.write(
        "assets/icons/dark/navigation/arrow_left.svg",
        "<svg>same</svg>",
    );
    fixture.write(
        "assets/icons/dark/navigation/arrow_right.svg",
        "<svg>same</svg>",
    );

    assert!(SvgOps::lint_duplicate_svgs(fixture.root.path()).is_empty());
}
