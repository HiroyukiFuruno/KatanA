use katana_linter::rules::FrameStrokeOps;
use std::path::Path;

#[test]
fn detects_frame_builder_and_painter_strokes() {
    let source = r"fn render() {
        Frame::default().fill(color).stroke(stroke);
        painter.rect_stroke(rect, rounding, stroke, kind);
        unrelated.stroke(stroke);
    }";
    let syntax = syn::parse_file(source).unwrap();
    let violations = FrameStrokeOps::lint(Path::new("view.rs"), &syntax);
    assert_eq!(violations.len(), 2);
    assert!(
        violations
            .iter()
            .any(|v| v.message.contains("Frame `.stroke()`"))
    );
    assert!(violations.iter().any(|v| v.message.contains("rect_stroke")));
    assert!(FrameStrokeOps::lint(Path::new("theme_bridge.rs"), &syntax).is_empty());
}
