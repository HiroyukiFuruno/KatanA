use super::*;
#[test]
fn viewer_state_preserves_view_when_texture_identity_is_same() {
    let ctx = egui::Context::default();
    let image = rasterized_test_image(vec![0, 0, 0, 255]);
    let identity = ViewerTextureIdentity::rasterized(&image);
    let background = crate::theme_bridge::BLACK;
    let mut state = ViewerState::default();
    state.prepare_texture(identity, background);
    state.texture = Some(ctx.load_texture(
        "same_identity",
        egui::ColorImage::from_rgba_unmultiplied([1, 1], &image.rgba),
        egui::TextureOptions::LINEAR,
    ));
    state.texture_background = Some(background);
    state.zoom_in();
    state.pan_right();

    state.prepare_texture(identity, background);

    assert!(state.texture.is_some());
    assert_eq!(state.zoom, 1.25);
    assert_eq!(state.pan, egui::vec2(50.0, 0.0));
}

#[test]
fn viewer_state_resets_view_when_rasterized_texture_identity_changes() {
    let ctx = egui::Context::default();
    let first = rasterized_test_image(vec![0, 0, 0, 255]);
    let second = rasterized_test_image(vec![255, 0, 0, 255]);
    let background = crate::theme_bridge::BLACK;
    let mut state = ViewerState::default();
    state.prepare_texture(ViewerTextureIdentity::rasterized(&first), background);
    state.texture = Some(ctx.load_texture(
        "first_identity",
        egui::ColorImage::from_rgba_unmultiplied([1, 1], &first.rgba),
        egui::TextureOptions::LINEAR,
    ));
    state.texture_background = Some(background);
    state.zoom_in();
    state.pan_right();

    state.prepare_texture(ViewerTextureIdentity::rasterized(&second), background);

    assert!(state.texture.is_none());
    assert_eq!(state.zoom, 1.0);
    assert_eq!(state.pan, egui::Vec2::ZERO);
    assert_eq!(
        state.texture_identity,
        Some(ViewerTextureIdentity::rasterized(&second))
    );
}

#[test]
fn show_rasterized_resets_state_when_image_content_changes() {
    let ctx = egui::Context::default();
    let first = rasterized_test_image(vec![0, 0, 0, 255]);
    let second = rasterized_test_image(vec![255, 0, 0, 255]);
    let mut state = ViewerState::default();
    render_test_rasterized_image(&ctx, &mut state, &first);
    let first_identity = state.texture_identity;
    assert!(state.texture.is_some());
    state.zoom_in();
    state.pan_right();

    render_test_rasterized_image(&ctx, &mut state, &second);

    assert_ne!(state.texture_identity, first_identity);
    assert!(state.texture.is_some());
    assert_eq!(state.zoom, 1.0);
    assert_eq!(state.pan, egui::Vec2::ZERO);
}

#[test]
fn show_rasterized_keeps_texture_when_controls_are_hidden() {
    let ctx = egui::Context::default();
    let image = rasterized_test_image(vec![0, 0, 0, 255]);
    let mut state = ViewerState::default();

    render_test_rasterized_image(&ctx, &mut state, &image);
    assert!(state.texture.is_some());
}

#[test]
fn hidden_rasterized_image_ignores_saved_transform_and_reuses_texture() {
    let ctx = crate::test_ui::Context::default();
    let image = rasterized_test_image(vec![0, 0, 0, 255]);
    let mut state = ViewerState::default();
    let original = hidden_image_mesh_positions(&ctx, &mut state, &image);
    let texture_id = state.texture.as_ref().unwrap().id();
    state.zoom = 3.0;
    state.pan = egui::vec2(100.0, 200.0);
    let transformed = hidden_image_mesh_positions(&ctx, &mut state, &image);
    assert!(!original.is_empty());
    assert_eq!(transformed, original);
    assert_eq!(state.texture.as_ref().unwrap().id(), texture_id);
    assert_eq!(state.zoom, 3.0);
    assert_eq!(state.pan, egui::vec2(100.0, 200.0));
}

fn hidden_image_mesh_positions(
    ctx: &crate::test_ui::Context,
    state: &mut ViewerState,
    image: &katana_core::markdown::svg_rasterize::RasterizedSvg,
) -> Vec<egui::Pos2> {
    let output = ctx.run_ui(egui::RawInput::default(), |ui| {
        ImageLogicOps::show_rasterized(
            ui,
            image,
            "Mermaid diagram",
            0,
            super::image_raster::RasterizedInteraction::Hidden { state: Some(state) },
            |_, _, _| {},
        );
    });
    let texture_id = state.texture.as_ref().unwrap().id();
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::epaint::Shape::Mesh(mesh) if mesh.texture_id == texture_id => Some(mesh),
            _ => None,
        })
        .flat_map(|mesh| mesh.vertices.iter().map(|vertex| vertex.pos))
        .collect()
}
