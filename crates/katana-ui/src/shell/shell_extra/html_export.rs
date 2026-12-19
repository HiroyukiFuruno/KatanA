use super::*;

#[test]
pub(crate) fn export_html_to_tmp_writes_html_file() {
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::dark();
    let filename = "katana_test_export.html";
    let result = ShellLogicOps::export_named_html_to_tmp("# Hello", filename, preset, None);
    let path = result.unwrap();
    assert!(path.exists(), "HTML file must exist at {}", path.display());
    let contents = std::fs::read_to_string(&path).unwrap();
    assert!(
        contents.to_ascii_lowercase().contains("<!doctype html>"),
        "Output must be valid HTML"
    );
    assert!(contents.contains("Hello"), "Output must contain heading");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn export_html_with_theme_preserves_explicit_table_header_colors() {
    let mut theme = katana_core::markdown::ExportConfig::theme_from_preset(
        katana_core::markdown::color_preset::DiagramColorPreset::dark(),
    );
    theme.table_border = Some("#334455".to_string());
    theme.table_header_background = Some("#123456".to_string());
    theme.table_even_row_background = Some("#223344".to_string());
    let source = "| Key | Value |\n| --- | --- |\n| Theme | Export |\n";
    let filename = "katana_themed_table_export.html";

    let path = ShellLogicOps::export_named_html_to_tmp_with_theme(source, filename, theme, None)
        .expect("themed HTML export must succeed");
    let contents = std::fs::read_to_string(&path).unwrap();

    assert!(
        contents.contains("--kdv-table-header:#123456;"),
        "HTML export must use the active KatanA table header token: {contents}"
    );
    assert!(
        contents.contains("--kdv-table-even:#223344;"),
        "HTML export must use the active KatanA table stripe token: {contents}"
    );
    assert!(
        contents.contains("--kdv-table-border:#334455;"),
        "HTML export must use the active KatanA table border token: {contents}"
    );

    let _ = std::fs::remove_file(&path);
}

#[test]
fn export_status_messages_do_not_show_raw_lucide_templates() {
    let locales = [
        ("en", include_str!("../../../locales/en.json")),
        ("ja", include_str!("../../../locales/ja.json")),
    ];

    for (language, json) in locales {
        let messages: crate::i18n::I18nMessages = serde_json::from_str(json)
            .unwrap_or_else(|e| panic!("{language}.json must deserialize: {e}"));
        let message =
            crate::i18n::I18nOps::tf(&messages.export.exporting, &[("filename", "sample.html")]);

        assert!(
            !message.contains("{{lucide:"),
            "{language} export status must not show raw icon template: {message}"
        );
    }
}

#[test]
fn export_html_to_tmp_does_not_leak_templates_or_raw_mermaid_code() {
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::dark();
    let source = "# Diagram\n\n```mermaid\ngraph TD\n  A[Start] --> B[Done]\n```\n";
    let path = crate::test_render_env::RenderEnvLock::with_lock(|| {
        /* WHY: KRR materializes the embedded runtime assets lazily. Warm the runtime
         * before asserting export markup so this unit test does not conflate asset
         * initialization with the export contract. */
        let _ = katana_core::markdown::MarkdownRenderOps::render_with_katana_renderer(
            "```mermaid\ngraph TD; Warmup-->Ready\n```",
        );
        ShellLogicOps::export_named_html_to_tmp(source, "katana_template_export.html", preset, None)
    })
    .expect("generation must succeed");
    assert_rendered_mermaid(&path);
    let _ = std::fs::remove_file(&path);
}
fn assert_rendered_mermaid(path: &std::path::Path) {
    let contents = std::fs::read_to_string(path).unwrap();

    assert!(
        !contents.contains("{{lucide:"),
        "HTML export must not contain raw icon templates"
    );
    assert!(
        !contents.contains("language-mermaid"),
        "HTML export must not contain raw Mermaid code block markup"
    );
    assert!(
        !contents.contains("graph TD"),
        "HTML export must not contain raw Mermaid source"
    );
}

#[test]
pub(crate) fn export_html_to_tmp_path_is_in_temp_dir() {
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::dark();
    let filename = "katana_path_check.html";
    let path = ShellLogicOps::export_named_html_to_tmp("test", filename, preset, None).unwrap();
    let expected = std::env::temp_dir().join(filename);
    let canon_path = path.canonicalize().unwrap_or(path.clone());
    let canon_expected = expected.canonicalize().unwrap_or(expected);
    assert_eq!(canon_path, canon_expected);
    let _ = std::fs::remove_file(&path);
}

#[test]
pub(crate) fn export_html_to_tmp_path_is_canonicalizable() {
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::dark();
    let path =
        ShellLogicOps::export_named_html_to_tmp("# Test", "katana_canon_test.html", preset, None)
            .expect("generation must succeed");
    let canonical = path
        .canonicalize()
        .unwrap_or_else(|e| panic!("path {} must be canonicalizable: {e}", path.display()));
    assert!(
        canonical.is_absolute(),
        "canonical path must be absolute: {}",
        canonical.display()
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn export_html_file_url_is_valid_and_openable() {
    let preset = katana_core::markdown::color_preset::DiagramColorPreset::dark();
    let path =
        ShellLogicOps::export_named_html_to_tmp("# URL Test", "katana_url_test.html", preset, None)
            .expect("generation must succeed");

    assert_openable_file_url(&path);
    let _ = std::fs::remove_file(&path);
}
fn assert_openable_file_url(path: &std::path::Path) {
    let url = if cfg!(windows) {
        format!("file:///{}", path.display().to_string().replace('\\', "/"))
    } else {
        format!("file://{}", path.display())
    };

    assert!(
        url.starts_with("file:///"),
        "URL must start with file:/// (3 slashes), got: {url}"
    );

    /* WHY: Verify the original path (which we used to construct the URL) still exists */
    assert!(
        path.exists(),
        "path used to construct URL must exist: {} (url={url})",
        path.display()
    );

    /* WHY: Verify the canonical path is also valid and exists */
    let canonical = path.canonicalize().unwrap();
    assert!(
        canonical.exists(),
        "canonical path must exist: {}",
        canonical.display()
    );
}
