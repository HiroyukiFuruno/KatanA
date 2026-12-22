#[test]
fn display_name_is_katana() {
    assert_eq!(APP_DISPLAY_NAME, "KatanA");
}

#[test]
fn product_name_is_katana_desktop() {
    assert_eq!(APP_PRODUCT_NAME, "KatanA Desktop");
}

#[test]
fn version_is_not_empty_and_semver() {
    assert!(!APP_VERSION.is_empty());
    let parts: Vec<&str> = APP_VERSION.split('.').collect();
    assert!(parts.len() >= 2, "Version should be semver: {APP_VERSION}");
    for part in &parts {
        let clean_part = part
            .split(|c| ['-', '+'].contains(&c))
            .next()
            .unwrap_or(part);
        assert!(
            clean_part.parse::<u32>().is_ok(),
            "'{clean_part}' is not a number in version {APP_VERSION}"
        );
    }
}

#[test]
fn build_is_not_empty() {
    assert!(!APP_BUILD.is_empty(), "APP_BUILD must not be empty");
}

#[test]
fn copyright_contains_year_and_project() {
    assert!(APP_COPYRIGHT.contains('©'));
    assert!(APP_COPYRIGHT.contains("KatanA Project"));
}

#[test]
fn copyright_year_matches_current_year() {
    let year_str: String = APP_COPYRIGHT
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    let copyright_year: u32 = year_str
        .parse()
        .expect("Copyright should contain a 4-digit year");
    let current_year = time::OffsetDateTime::now_utc().year() as u32;
    assert_eq!(
        copyright_year, current_year,
        "Copyright year ({copyright_year}) does not match current year ({current_year}). Update APP_COPYRIGHT."
    );
}

#[test]
fn description_fits_single_line() {
    const MAX_DESCRIPTION_LEN: usize = 60;
    let len = APP_DESCRIPTION.len();
    assert!(
        len <= MAX_DESCRIPTION_LEN,
        "APP_DESCRIPTION is {len} chars (max {MAX_DESCRIPTION_LEN}). \
         Shorten it so it fits on one line in the About dialog.",
    );
}

#[test]
fn repository_url_uses_correct_github_account() {
    const EXPECTED_BASE: &str = "https://github.com/HiroyukiFuruno/KatanA";
    assert_eq!(
        APP_REPOSITORY, EXPECTED_BASE,
        "Repository URL must be {EXPECTED_BASE}"
    );
    assert!(
        APP_DOCS_URL.starts_with(EXPECTED_BASE),
        "Docs URL must start with {EXPECTED_BASE}"
    );
    assert!(
        APP_ISSUES_URL.starts_with(EXPECTED_BASE),
        "Issues URL must start with {EXPECTED_BASE}"
    );
}

#[test]
fn binary_name_matches_display_name() {
    let cargo_toml =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
            .expect("Cargo.toml should be readable");
    let in_bin_section = cargo_toml
        .lines()
        .skip_while(|line| !line.starts_with("[[bin]]"))
        /* WHY: skip the [[bin]] line itself */
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .find(|line| line.trim().starts_with("name"))
        .expect("[[bin]] section should have a name field");
    let bin_name = in_bin_section
        .split('=')
        .nth(1)
        .unwrap()
        .trim()
        .trim_matches('"');
    assert_eq!(
        bin_name, APP_DISPLAY_NAME,
        "Binary name '{bin_name}' in Cargo.toml must match APP_DISPLAY_NAME '{APP_DISPLAY_NAME}' for Dock label"
    );
}
