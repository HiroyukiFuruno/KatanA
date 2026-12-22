#[test]
fn system_info_os_is_valid() {
    let info = AboutInfoOps::system_info();
    assert!(!info.os.is_empty());
    let valid = ["macos", "linux", "windows"];
    assert!(
        valid.contains(&info.os.as_str()),
        "Unexpected OS: {}",
        info.os
    );
}

#[test]
fn system_info_arch_is_valid() {
    let info = AboutInfoOps::system_info();
    assert!(!info.arch.is_empty());
    let valid = ["aarch64", "x86_64", "x86", "arm"];
    assert!(
        valid.contains(&info.arch.as_str()),
        "Unexpected arch: {}",
        info.arch
    );
}

#[test]
fn system_info_rustc_version_matches_toolchain() {
    let info = AboutInfoOps::system_info();
    assert!(!info.rustc_version.is_empty());
    assert!(
        info.rustc_version.starts_with("rustc"),
        "Expected 'rustc ...' but got: {}",
        info.rustc_version
    );
    let output = std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .expect("rustc should be available");
    let expected = String::from_utf8_lossy(&output.stdout).trim().to_string();
    assert_eq!(
        info.rustc_version, expected,
        "Compiled-in version must match current toolchain"
    );
}

#[test]
fn license_is_mit() {
    assert_eq!(APP_LICENSE, "MIT License");
}

#[test]
fn repository_url_is_https() {
    assert!(APP_REPOSITORY.starts_with("https://"));
    assert!(APP_REPOSITORY.contains("github.com"));
}

#[test]
fn docs_url_is_under_repository() {
    assert!(APP_DOCS_URL.starts_with(APP_REPOSITORY));
}

#[test]
fn issues_url_is_under_repository() {
    assert!(APP_ISSUES_URL.starts_with(APP_REPOSITORY));
    assert!(APP_ISSUES_URL.contains("issues"));
}

#[test]
fn sponsor_url_is_valid() {
    assert!(
        APP_SPONSOR_URL.starts_with("https://"),
        "Sponsor URL must be HTTPS"
    );
    assert!(
        APP_SPONSOR_URL.contains("github.com/sponsors"),
        "Sponsor URL must point to GitHub Sponsors"
    );
}

#[test]
fn about_info_contains_all_fields() {
    let info = AboutInfoOps::about_info();
    assert_eq!(info.product_name, APP_PRODUCT_NAME);
    assert_eq!(info.version, APP_VERSION);
    assert_eq!(info.build, APP_BUILD);
    assert_eq!(info.copyright, APP_COPYRIGHT);
    assert_eq!(info.license, APP_LICENSE);
    assert_eq!(info.description, APP_DESCRIPTION);
    assert_eq!(info.repository, APP_REPOSITORY);
    assert_eq!(info.website_url, APP_WEBSITE_URL);
    assert_eq!(info.docs_url, APP_DOCS_URL);
    assert_eq!(info.issues_url, APP_ISSUES_URL);
    assert_eq!(info.sponsor_url, APP_SPONSOR_URL);
    assert!(!info.system.os.is_empty());
    assert!(!info.system.arch.is_empty());
}

#[test]
fn about_info_system_matches_standalone() {
    let info = AboutInfoOps::about_info();
    let standalone = AboutInfoOps::system_info();
    assert_eq!(info.system, standalone);
}
