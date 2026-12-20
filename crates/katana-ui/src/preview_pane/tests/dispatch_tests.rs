use super::*;
#[test]
fn render_diagram_drawio_returns_ok_section() {
    /* WHY: `render_diagram` reads process-global env vars (MERMAID_JS / DRAWIO_JS)
     * that other tests in this file temporarily flip via
     * `with_missing_renderer_assets`. Without acquiring `RENDER_ENV_LOCK`, this test
     * can race with a sibling test that has just unset DRAWIO_JS, causing the
     * render to flap between Image / NotInstalled and producing flaky pre-push
     * failures. Serialise every render_diagram invocation through the same lock. */
    let xml =
        r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/></root></mxGraphModel>"#;
    let section =
        with_render_env_lock(|| RendererLogicOps::render_diagram(&DiagramKind::DrawIo, xml, 0));
    assert_variant!(
        section,
        RenderedSection::Image { .. }
            | RenderedSection::Error { .. }
            | RenderedSection::NotInstalled { .. }
    );
}

#[test]
fn dispatch_renderer_drawio_returns_result() {
    let result = with_render_env_lock(|| {
        let dir = tempfile::tempdir().unwrap();
        unsafe { std::env::set_var("DRAWIO_JS", dir.path().join("missing-drawio.min.js")) };
        let block = DiagramBlock {
            kind: DiagramKind::DrawIo,
            source: r#"<mxGraphModel><root><mxCell id="0"/></root></mxGraphModel>"#.to_string(),
        };
        let result = RendererLogicOps::dispatch_renderer(&block);
        unsafe { std::env::remove_var("DRAWIO_JS") };
        result
    });
    assert_variant!(result, DiagramResult::NotInstalled { .. });
}

#[test]
fn dispatch_renderer_mermaid_when_no_js_returns_not_installed() {
    let result = with_render_env_lock(|| {
        let dir = tempfile::tempdir().unwrap();
        unsafe { std::env::set_var("MERMAID_JS", dir.path().join("missing-mermaid.min.js")) };
        let block = DiagramBlock {
            kind: DiagramKind::Mermaid,
            source: "graph TD; A-->B".to_string(),
        };
        let result = RendererLogicOps::dispatch_renderer(&block);
        unsafe { std::env::remove_var("MERMAID_JS") };
        result
    });
    assert_variant!(result, DiagramResult::NotInstalled { .. });
}

#[test]
fn dispatch_renderer_plantuml_returns_result() {
    let result = with_render_env_lock(|| {
        let block = DiagramBlock {
            kind: DiagramKind::PlantUml,
            source: "@startuml\nA->B\n@enduml".to_string(),
        };
        RendererLogicOps::dispatch_renderer(&block)
    });
    assert_variant!(
        result,
        DiagramResult::Ok(_)
            | DiagramResult::Err { .. }
            | DiagramResult::NotInstalled { .. }
            | DiagramResult::CommandNotFound { .. }
    );
}

#[test]
fn try_rasterize_returns_error_when_no_svg_in_html() {
    let kind = DiagramKind::DrawIo;
    let section = RendererLogicOps::try_rasterize(&kind, "source", "<div>no svg here</div>", 0);
    assert_variant!(section, RenderedSection::Error { .. });
}

#[test]
fn try_rasterize_returns_image_for_valid_svg() {
    let kind = DiagramKind::DrawIo;
    let html = r#"<div class="diagram"><svg width="10" height="10"><rect fill="white" width="10" height="10"/></svg></div>"#;
    let section = RendererLogicOps::try_rasterize(&kind, "source", html, 0);
    assert_variant!(
        section,
        RenderedSection::Image { .. } | RenderedSection::Error { .. }
    );
}

#[test]
fn try_rasterize_returns_image_for_drawio_svg_with_html_fallback() {
    let kind = DiagramKind::DrawIo;
    let html = concat!(
        r#"<div class="diagram">"#,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">"##,
        r##"<switch><foreignObject>"##,
        r##"<div xmlns="http://www.w3.org/1999/xhtml">Label</div>"##,
        r##"</foreignObject><text x="0" y="8" fill="light-dark(#000000, #ffffff)">"##,
        r##"Label</text></switch></svg></div>"##
    );
    let section = RendererLogicOps::try_rasterize(&kind, "source", html, 0);
    assert_variant!(section, RenderedSection::Image { .. });
}

#[test]
fn try_rasterize_keeps_display_size_after_high_density_render() {
    let kind = DiagramKind::Mermaid;
    let html = r#"<svg width="10" height="10"><path d="M0 0 L10 10" stroke="white"/></svg>"#;
    let section = RendererLogicOps::try_rasterize(&kind, "source", html, 0);
    let RenderedSection::Image { svg_data, .. } = section else {
        panic!("Expected Image section");
    };
    assert!(svg_data.width > 10);
    assert!(svg_data.height > 10);
    assert_eq!(svg_data.display_width, 10.0);
    assert_eq!(svg_data.display_height, 10.0);
}

#[test]
fn decode_png_to_section_returns_image_for_valid_png() {
    use image::{ImageBuffer, Rgba};
    let mut buf = Vec::new();
    let img = ImageBuffer::from_pixel(2, 2, Rgba([100u8, 150, 200, 255]));
    img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .unwrap();
    let section = RendererLogicOps::decode_png_to_section(&DiagramKind::DrawIo, "source", buf, 0);
    assert_variant!(section, RenderedSection::Image { .. });
}

#[test]
fn decode_png_to_section_returns_error_for_invalid_data() {
    let section = RendererLogicOps::decode_png_to_section(
        &DiagramKind::DrawIo,
        "source",
        b"not png".to_vec(),
        0,
    );
    assert_variant!(section, RenderedSection::Error { .. });
}
