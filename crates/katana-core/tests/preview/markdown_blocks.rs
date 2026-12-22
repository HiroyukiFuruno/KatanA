#[test]
fn flatten_strips_indented_code_fence_in_list() {
    let source = "1. Step one\n\n   ```bash\n   echo hello\n   ```\n\n1. Step two\n";
    let result = PreviewFlattenOps::flatten_list_code_blocks(source);
    assert!(
        result.contains("\n```bash\n"),
        "Opening fence should be de-indented: {result:?}"
    );
    assert!(
        result.contains("echo hello\n```\n"),
        "Content and closing fence should be de-indented: {result:?}"
    );
}

#[test]
fn flatten_leaves_toplevel_code_block_unchanged() {
    let source = "# Title\n\n```rust\nfn main() {}\n```\n";
    let result = PreviewFlattenOps::flatten_list_code_blocks(source);
    assert_eq!(result, source);
}

#[test]
fn flatten_handles_multiple_code_blocks_in_one_item() {
    let source = "1. Step\n\n   ```bash\n   cmd1\n   ```\n\n   ```bash\n   cmd2\n   ```\n";
    let result = PreviewFlattenOps::flatten_list_code_blocks(source);
    let count = result.matches("\n```bash\n").count()
        + if result.starts_with("```bash\n") {
            1
        } else {
            0
        };
    assert!(
        count >= 2,
        "Expected 2 de-indented fences, got {count} in: {result:?}"
    );
}

#[test]
fn flatten_preserves_no_trailing_newline() {
    let source = "text\n   ```\n   code\n   ```";
    let result = PreviewFlattenOps::flatten_list_code_blocks(source);
    assert!(
        !result.ends_with("\n\n"),
        "Should not add extra trailing newline"
    );
}

#[test]
fn html_blocks_remain_in_markdown_sections_for_pulldown_cmark() {
    let src = "text\n<p align=\"center\">\n  <img src=\"a.png\" alt=\"A\">\n</p>\nmore text\n<h1 align=\"center\">Title</h1>";
    let sections = PreviewSectionOps::split_into_sections(src);
    assert_eq!(sections.len(), 1);
    if let PreviewSection::Markdown(ref s, _) = sections[0] {
        assert!(s.contains("text"), "Expected 'text' in markdown");
        assert!(
            s.contains("<p align=\"center\">"),
            "HTML blocks must stay inside Markdown section"
        );
        assert!(
            s.contains("<img src=\"a.png\""),
            "Expected img tag in markdown"
        );
        assert!(
            s.contains("<h1 align=\"center\">Title</h1>"),
            "Expected h1 tag in markdown"
        );
        assert!(s.contains("more text"), "Expected 'more text' in markdown");
    } else {
        panic!("Expected Markdown section");
    }
}
