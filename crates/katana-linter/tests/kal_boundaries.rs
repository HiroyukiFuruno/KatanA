use katana_ast_lint::{KatanaAstLint, Violation, config::KalConfig};
use std::fs;

fn after_external_test_module(body_lines: usize) -> Vec<Violation> {
    let project = tempfile::tempdir().expect("create KAL fixture");
    let src = project.path().join("src");
    fs::create_dir(&src).expect("create fixture sources");
    let source = format!(
        "#[cfg(test)]\nmod external;\n{}fn span_probe(\n) {{\n{}}}\n",
        "const _: () = ();\n".repeat(168),
        "\n".repeat(body_lines),
    );
    let file = src.join("lib.rs");
    fs::write(&file, source).expect("write boundary fixture");
    let mut config: KalConfig =
        serde_json::from_str(include_str!("../../../kal.json")).expect("workspace KAL policy");
    let root = katana_linter::utils::LinterFileOps::workspace_root().expect("workspace root");
    for input in config.rules.values_mut().flat_map(|rule| &mut rule.inputs) {
        *input = root.join(&*input);
    }
    config.source_roots = vec![src];
    KatanaAstLint::with_config(config)
        .violations()
        .into_iter()
        .filter(|violation| violation.file == file)
        .collect()
}

#[test]
fn ast_linter_shared_kal_counts_production_after_external_tests() {
    let at_limit = after_external_test_module(29);
    assert!(at_limit.is_empty(), "{at_limit:?}");
    let over = after_external_test_module(30);
    assert_eq!(over.len(), 2, "{over:?}");
    assert!(over.iter().any(|v| v.message.contains("current: 201")));
    let function = over
        .iter()
        .find(|v| v.message.contains("span_probe"))
        .expect("function length violation");
    assert!(function.message.contains("current: 31"));
    assert_eq!((function.line, function.column), (171, 4));
}
