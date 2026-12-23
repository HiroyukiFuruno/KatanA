use super::*;
use std::path::PathBuf;

#[test]
fn detects_raw_command_new() {
    let code = r#"fn call_process() { let mut cmd = std::process::Command::new("ls"); }"#;
    let syntax = syn::parse_file(code).unwrap();
    let violations = ProcessCommandOps::lint(&PathBuf::from("fake.rs"), &syntax);
    assert_eq!(violations.len(), 1);
    assert!(
        violations[0]
            .message
            .contains("ProcessService::create_command")
    );
}

#[test]
fn ignores_command_in_process_service_facade() {
    let code = r#"fn call_process() { let mut cmd = std::process::Command::new("ls"); }"#;
    let syntax = syn::parse_file(code).unwrap();
    let violations = ProcessCommandOps::lint(
        &PathBuf::from("crates/katana-core/src/system/process.rs"),
        &syntax,
    );
    assert_eq!(violations.len(), 0);
}

#[test]
fn ignores_command_in_build_support_facade() {
    let code = r#"fn helper() { let _ = std::process::Command::new("rustc"); }"#;
    let syntax = syn::parse_file(code).unwrap();
    let violations = ProcessCommandOps::lint(
        &PathBuf::from("crates/katana-ui/build_support/process.rs"),
        &syntax,
    );
    assert_eq!(violations.len(), 0);
}

#[test]
fn detects_raw_command_new_in_build_script() {
    let code = r#"fn main() { let _ = std::process::Command::new("rustc"); }"#;
    let syntax = syn::parse_file(code).unwrap();
    let violations =
        ProcessCommandOps::lint_build_script(&PathBuf::from("crates/katana-ui/build.rs"), &syntax);
    assert_eq!(violations.len(), 1);
    assert!(violations[0].message.contains("create_build_command"));
}

#[test]
fn detects_raw_command_new_in_scripts() {
    let code = r#"fn launch() { let _ = std::process::Command::new("ffmpeg"); }"#;
    let syntax = syn::parse_file(code).unwrap();
    let violations = ProcessCommandOps::lint(
        &PathBuf::from("scripts/screenshot/src/executor_harness.rs"),
        &syntax,
    );
    assert_eq!(violations.len(), 1);
}

#[test]
fn allowlist_does_not_match_substring_only() {
    let code = r#"fn foo() { let _ = std::process::Command::new("ls"); }"#;
    let syntax = syn::parse_file(code).unwrap();
    let violations = ProcessCommandOps::lint(
        &PathBuf::from("crates/some-feature/src/process.rs"),
        &syntax,
    );
    assert_eq!(violations.len(), 1);
}

#[test]
fn allowlist_can_be_overridden() {
    let code = r#"fn foo() { let _ = std::process::Command::new("ls"); }"#;
    let syntax = syn::parse_file(code).unwrap();
    let custom = ["my/own/facade.rs"];
    let violations = ProcessCommandOps::lint_with_allowlist(
        &PathBuf::from("my/own/facade.rs"),
        &syntax,
        &custom,
    );
    assert_eq!(violations.len(), 0);
}
