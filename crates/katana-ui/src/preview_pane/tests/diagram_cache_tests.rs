use super::*;
#[test]
fn full_render_uses_cache_hit_without_dispatching_renderer() {
    with_cached_mermaid_pane(false, |pane| {
        pane.wait_for_renders();
        match pane.sections.first() {
            Some(RenderedSection::Image { .. }) => {}
            other => panic!("expected cached SVG image, got {other:?}"),
        }
    });
}

#[test]
fn force_full_render_bypasses_cached_diagram_section() {
    with_cached_mermaid_pane(true, |pane| {
        match pane.sections.first() {
            Some(RenderedSection::Pending { .. }) => {}
            other => panic!("force render should bypass cached SVG, got {other:?}"),
        }
        pane.wait_for_renders();
    });
}

#[test]
fn cache_key_differs_by_theme() {
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    use katana_core::markdown::color_preset::DiagramColorPreset;

    let path = std::path::Path::new("/tmp/test.md");
    let kind = DiagramKind::Mermaid;
    let source = "graph TD; A-->B";

    DiagramColorPreset::set_dark_mode(true);
    let key_dark = RendererLogicOps::get_cache_key(path, &kind, source);

    DiagramColorPreset::set_dark_mode(false);
    let key_light = RendererLogicOps::get_cache_key(path, &kind, source);

    DiagramColorPreset::set_dark_mode(true);

    assert_ne!(
        key_dark, key_light,
        "Cache key must differ between dark and light themes"
    );
}

#[test]
fn diagram_cache_key_includes_document_path_partition() {
    let first_path = std::path::Path::new("/tmp/first.md");
    let second_path = std::path::Path::new("/tmp/second.md");
    let kind = DiagramKind::Mermaid;
    let source = "graph TD; A-->B";

    let first_key = RendererLogicOps::get_cache_key(first_path, &kind, source);
    let second_key = RendererLogicOps::get_cache_key(second_path, &kind, source);

    assert_ne!(first_key, second_key);
    assert!(first_key.contains("/mermaid/"));
}

#[test]
fn diagram_cache_key_changes_when_diagram_content_changes() {
    let path = std::path::Path::new("/tmp/test.md");
    let kind = DiagramKind::Mermaid;

    let first_key = RendererLogicOps::get_cache_key(path, &kind, "graph TD; A-->B");
    let second_key = RendererLogicOps::get_cache_key(path, &kind, "graph TD; A-->C");

    assert_ne!(first_key, second_key);
}

#[test]
fn mermaid_cache_key_ignores_legacy_renderer_env() {
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    let path = std::path::Path::new("/tmp/test.md");
    let kind = DiagramKind::Mermaid;
    let source = "graph TD; A-->B";

    unsafe { std::env::remove_var("KATANA_MERMAID_RENDERER") };
    let default_key = RendererLogicOps::get_cache_key(path, &kind, source);

    unsafe { std::env::set_var("KATANA_MERMAID_RENDERER", "rust-js") };
    let rust_js_key = RendererLogicOps::get_cache_key(path, &kind, source);

    unsafe { std::env::remove_var("KATANA_MERMAID_RENDERER") };
    assert_eq!(default_key, rust_js_key);
    assert!(default_key.contains("/mermaid/"));
}
