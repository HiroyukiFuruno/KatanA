use super::*;

#[test]
fn transform_preserves_zenuml_mermaid_fence_when_dependency_is_missing() {
    let source = "before\n```mermaid\nzenuml\n    title Order Service\n```\nafter";
    let result =
        MarkdownFenceOps::transform_diagram_blocks(source, &ZenumlDependencyMissingRenderer);
    assert_eq!(result, source);
}

#[test]
fn transform_with_png_renderer_embeds_base64_in_output() {
    let source = "# Hello\n\n```mermaid\ngraph TD; A-->B\n```\n\nAfter";
    let result = MarkdownFenceOps::transform_diagram_blocks(source, &PngTestRenderer);
    assert!(result.contains("data:image/png;base64,"));
    assert!(result.contains("After"));
}

#[test]
fn transform_unrecognized_fence_remains_unchanged() {
    let source = "```unknown_lang\ncontent\n```";
    let result = MarkdownFenceOps::transform_diagram_blocks(source, &NoOpRenderer);
    assert_eq!(result, source);
}

#[test]
fn transform_handles_drawio_at_start() {
    let source = "<mxGraphModel><root></root></mxGraphModel>After";
    let result = MarkdownFenceOps::transform_diagram_blocks(source, &NoOpRenderer);
    assert!(result.contains("After"));
}

#[test]
fn transform_handles_drawio_unclosed() {
    let source = "Before\n<mxGraphModel><root>";
    let result = MarkdownFenceOps::transform_diagram_blocks(source, &NoOpRenderer);
    assert_eq!(result, source);
}

#[test]
fn transform_handles_plantuml_at_start() {
    let source = "@startuml\nA->B\n@enduml After";
    let result = MarkdownFenceOps::transform_diagram_blocks(source, &NoOpRenderer);
    assert!(result.contains("After"));
}
