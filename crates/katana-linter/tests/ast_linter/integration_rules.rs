#[test]
fn ast_linter_global_menu_parity() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let all_violations = GlobalMenuParityOps::lint(root);
    ViolationReporterOps::panic(
        "global-menu-parity",
        "Fix: Windows/Linux global menu modules (`global_menu*.rs`) and macOS native menu (`native_menu/mod.rs` & `macos_menu.m`) must have parity in their available `AppAction` variants. Ensure any action added to one is also added to the other.",
        &all_violations,
    );
}

#[test]
fn ast_linter_foreground_surface_blocks_lower_ui() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let all_violations = ForegroundSurfaceOps::lint(root);
    ViolationReporterOps::panic(
        "foreground-surface",
        "Fix: Foreground overlays such as modals, context menus, and slideshow mode must block lower UI events.",
        &all_violations,
    );
}

#[test]
fn ast_linter_settings_alignment() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    use katana_linter::rules::domains::ui::settings_alignment::SettingsAlignmentOps;
    let all_violations = SettingsAlignmentOps::check_settings_alignment(root);
    ViolationReporterOps::panic(
        "settings-alignment",
        "Fix: Layout properties inside settings must use `AlignCenter` and `egui::Align::Max` to prevent alignment breakages. Do not use `LabeledToggle` in linter properties, `Align::Min`, or checkbox controls.",
        &all_violations,
    );
}

#[test]
fn ast_linter_shortcut_duplicates() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let all_violations = katana_linter::rules::domains::shortcut::ShortcutOps::lint(root);
    ViolationReporterOps::panic(
        "shortcut-duplicates",
        "Fix: Duplicate shortcuts are not allowed across commands. Ensure each OS shortcut mapping in `os_commands.json` is unique.",
        &all_violations,
    );
}

#[test]
fn ast_linter_no_direct_process_command_in_sources() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    AstLinterOps::run(
        "no-direct-process-command",
        "Fix: Route every process spawn through `ProcessService::create_command`. \
         In a build.rs, `include!(\"build_support/process.rs\")` and call `create_build_command`. \
         Direct `std::process::Command::new` is forbidden outside the allowlisted facades. \
         For Java on Windows, use the GUI-subsystem `javaw` launcher with `create_command` — \
         `Stdio::piped()` does not suppress console allocation when a GUI parent spawns a \
         console-subsystem child.",
        &headless_process_target_dirs(root),
        ProcessCommandOps::lint,
    );
}

#[test]
fn ast_linter_no_direct_process_command_in_build_scripts() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let build_scripts = LinterFileOps::collect_build_scripts(root);
    let mut violations: Vec<katana_linter::Violation> = Vec::new();
    for file in &build_scripts {
        match LinterParserOps::parse_file(file) {
            Ok(syntax) => violations.extend(ProcessCommandOps::lint_build_script(file, &syntax)),
            Err(errors) => violations.extend(errors),
        }
    }
    ViolationReporterOps::panic(
        "no-direct-process-command-build-scripts",
        "Fix: A build.rs called `std::process::Command::new` directly. \
         Add `include!(\"build_support/process.rs\")` to the build script and use \
         `create_build_command(...)` so Windows builds do not flash a console window.",
        &violations,
    );
}

#[test]
fn ast_linter_headless_process_build_scripts_are_discovered() {
    /* WHY: Regression guard. If `collect_build_scripts` ever returns an empty list (because
     * the walker max_depth, file name filter, or workspace layout regresses), the
     * `ast_linter_no_direct_process_command_in_build_scripts` test would silently pass
     * because there would be nothing to scan. This test fails fast in that case. */
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let build_scripts = LinterFileOps::collect_build_scripts(root);
    assert!(
        !build_scripts.is_empty(),
        "Expected at least one build.rs in crates/*; the build-script collector regressed."
    );
    assert!(
        build_scripts
            .iter()
            .any(|p| p.ends_with("katana-ui/build.rs")),
        "Expected crates/katana-ui/build.rs to be discovered by collect_build_scripts."
    );
}
