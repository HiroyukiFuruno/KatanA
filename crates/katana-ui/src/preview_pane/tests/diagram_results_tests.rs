use super::*;
#[test]
fn map_diagram_result_ok_delegates_to_try_rasterize() {
    let section = RendererLogicOps::map_diagram_result(
        &DiagramKind::DrawIo,
        "src",
        DiagramResult::Ok("<svg width=\"10\" height=\"10\"></svg>".to_string()),
        0,
    );
    assert_variant!(
        section,
        RenderedSection::Image { .. } | RenderedSection::Error { .. }
    );
}

#[test]
fn map_diagram_result_ok_png_delegates_to_decode() {
    use image::{ImageBuffer, Rgba};
    let mut buf = Vec::new();
    let img = ImageBuffer::from_pixel(2, 2, Rgba([0u8, 0, 0, 255]));
    img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .unwrap();
    let section = RendererLogicOps::map_diagram_result(
        &DiagramKind::Mermaid,
        "src",
        DiagramResult::OkPng(buf),
        0,
    );
    assert_variant!(section, RenderedSection::Image { .. });
}

#[test]
fn map_diagram_result_drawio_err_maps_to_code_block_markdown() {
    let section = RendererLogicOps::map_diagram_result(
        &DiagramKind::DrawIo,
        "src",
        DiagramResult::Err {
            source: "src".to_string(),
            error: "render failed".to_string(),
        },
        0,
    );
    match section {
        RenderedSection::Markdown(markdown, _) => {
            assert!(markdown.contains("not supported"));
            assert!(markdown.contains("```drawio"));
            assert!(markdown.contains("src"));
        }
        other => panic!("Expected Markdown, got {other:?}"),
    }
}

#[test]
fn map_diagram_result_plantuml_err_maps_to_error_section() {
    let section = RendererLogicOps::map_diagram_result(
        &DiagramKind::PlantUml,
        "src",
        DiagramResult::Err {
            source: "src".to_string(),
            error: "render failed".to_string(),
        },
        0,
    );
    assert_variant!(section, RenderedSection::Error { .. });
}

#[test]
fn map_diagram_result_command_not_found_maps_to_section() {
    let section = RendererLogicOps::map_diagram_result(
        &DiagramKind::Mermaid,
        "src",
        DiagramResult::CommandNotFound {
            tool_name: "renderer".to_string(),
            install_hint: "install renderer".to_string(),
            source: "src".to_string(),
        },
        0,
    );
    assert_variant!(section, RenderedSection::CommandNotFound { .. });
}

#[test]
fn map_diagram_result_not_installed_maps_to_section() {
    let section = RendererLogicOps::map_diagram_result(
        &DiagramKind::PlantUml,
        "src",
        DiagramResult::NotInstalled {
            kind: "PlantUML".to_string(),
            message: "runtime unavailable".to_string(),
        },
        0,
    );
    assert_variant!(section, RenderedSection::NotInstalled { .. });
}

#[test]
fn render_diagram_mermaid_produces_valid_section() {
    let section = with_missing_renderer_assets(|| {
        RendererLogicOps::render_diagram(&DiagramKind::Mermaid, "graph TD; A-->B", 0)
    });
    assert!(!matches!(section, RenderedSection::Pending { .. }));
}
