use super::*;

#[test]
fn page_frame_is_projected_without_owning_pdf_layout() {
    let frame = frame("representative.pdf");
    assert_eq!(frame.surface.kind(), DocumentSurfaceKind::Page);
    let fingerprint = frame
        .surface
        .page()
        .expect("page surface")
        .fingerprint
        .clone();
    let mut painter = DocumentFramePainter::default();

    let first = paint(&frame, &mut painter);
    let first_texture = painter.texture.as_ref().expect("page texture").id();
    let second = paint(&frame, &mut painter);
    assert_page_projection(
        &frame,
        &painter,
        &first,
        &second,
        first_texture,
        &fingerprint,
    );
}

fn assert_page_projection(
    frame: &DocumentFrame,
    painter: &DocumentFramePainter,
    first: &[DocumentSurfaceCommand],
    second: &[DocumentSurfaceCommand],
    first_texture: egui::TextureId,
    fingerprint: &str,
) {
    let fallback = page_fallback_commands(frame);
    assert!(matches!(first, [DocumentSurfaceCommand::Resize(_)]));
    assert_eq!(first, second);
    assert_eq!(painter.texture_fingerprint.as_deref(), Some(fingerprint));
    assert_eq!(
        painter.texture.as_ref().expect("reused texture").id(),
        first_texture
    );
    assert!(matches!(
        fallback.as_slice(),
        [DocumentSurfaceCommand::Resize(_)]
    ));
    assert!(format!("{painter:?}").contains(fingerprint));
}

fn page_fallback_commands(frame: &DocumentFrame) -> Vec<DocumentSurfaceCommand> {
    let context = crate::test_ui::Context::default();
    let mut fallback = Vec::new();
    let borders = Default::default();
    context.run_ui(input(), |ui| {
        fallback =
            super::super::painter_grid::paint(ui, &frame.surface, &borders).expect("grid paint");
    });
    fallback
}
