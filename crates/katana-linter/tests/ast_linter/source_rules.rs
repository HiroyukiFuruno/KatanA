#[test]
fn ast_linter_no_japanese_in_crates() {
    use ignore::WalkBuilder;
    let root = LinterFileOps::workspace_root()
        .expect("Test requirement")
        .join("crates");

    let (tx, rx) = std::sync::mpsc::channel();

    let walker = WalkBuilder::new(root).build_parallel();

    walker.run(|| {
        let tx = tx.clone();
        Box::new(move |result| {
            if let Ok(entry) = result {
                let path = entry.path();
                if path.is_file() {
                    if path.file_name().is_some_and(|name| name == "ja.json") {
                        return ignore::WalkState::Continue;
                    }

                    if path.components().any(|c| c.as_os_str() == "resources") {
                        return ignore::WalkState::Continue;
                    }

                    if let Ok(content) = std::fs::read_to_string(path) {
                        if path.extension().is_some_and(|extension| extension == "rs") {
                            for violation in japanese_source::scan(path, &content) {
                                let _ = tx.send(violation);
                            }
                        } else {
                            for (line_idx, line) in content.lines().enumerate() {
                                /* WHY: Detect Japanese specifically combining Hiragana and Katakana.
                                    We intentionally exclude pure Han ideographs (\p{Han}) because Katana includes Chinese locales (zh-TW, zh-CN)
                                    which must not trigger the Japanese check. */
                                if line.chars().any(japanese_source::is_japanese) {
                                    let _ = tx.send(format!("{}:{}: Please remove Japanese text or use Unicode escapes for test strings.", path.display(), line_idx + 1));
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            ignore::WalkState::Continue
        })
    });

    drop(tx);

    let mut violations = Vec::new();
    for failure in rx {
        violations.push(katana_linter::Violation {
            file: std::path::PathBuf::from(""),
            line: 0,
            column: 0,
            message: failure,
        });
    }

    if !violations.is_empty() {
        ViolationReporterOps::panic(
            "no-japanese-in-workspace",
            "Fix: Japanese text is permitted in Rust comments and documentation, but not in identifiers or code literals. Use Unicode escapes for test data. Other files retain the existing ja.json/resources exceptions.",
            &violations,
        );
    }
}

#[test]
fn ast_linter_no_hardcoded_os_commands() {
    let root = LinterFileOps::workspace_root().expect("Test requirement");
    let all_violations = katana_linter::rules::domains::os_command::OsCommandOps::lint(root);
    ViolationReporterOps::panic(
        "no-hardcoded-os-commands",
        "Fix: Do not hardcode OS shortcuts like `\\u{2318}` or use invalid placeholder keys. Use {{os_cmd:key}} in Markdown and resolve dynamically.",
        &all_violations,
    );
}
