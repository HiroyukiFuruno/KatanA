#[test]
#[cfg(target_os = "macos")]
fn test_font_jitter_5_tab_name() {
    assert_font_jitter("Tab Name", 14.0);
}

#[test]
#[cfg(target_os = "macos")]
fn test_font_jitter_6_monospace() {
    let preset = DiagramColorPreset::current();
    let fonts = SystemFontLoader::build_font_definitions(
        &preset.proportional_font_candidates,
        &preset.monospace_font_candidates,
        &preset.emoji_font_candidates,
        None,
        None,
    );
    let ctx = Context::default();
    ctx.set_fonts(fonts.into_inner());

    let text =
        "cd infrastructures/tools/crypt-decrypt \u{306e}\u{5fa9}\u{53f7}\u{5316}".to_string();
    let mut eng_glyph = None;
    let mut jpn_glyph = None;

    let mut primitives = vec![];
    crate::test_ui::TestUiOps::run(&ctx, Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let galley = ui.painter().layout_no_wrap(
                text.clone(),
                FontId::monospace(14.0),
                egui::Color32::WHITE,
            );
            eng_glyph = galley.rows[0].glyphs.iter().find(|g| g.chr == 'c').copied();
            jpn_glyph = galley.rows[0]
                .glyphs
                .iter()
                .find(|g| g.chr == '\u{5fa9}')
                .copied();

            let shapes = vec![egui::epaint::ClippedShape {
                clip_rect: egui::Rect::EVERYTHING,
                shape: egui::epaint::Shape::galley(egui::Pos2::ZERO, galley, egui::Color32::WHITE),
                transform_after_tessellation: egui::emath::TSTransform::IDENTITY,
            }];
            primitives = ui.ctx().tessellate(shapes, 1.0);
        });
    });

    let eng_glyph = eng_glyph.expect("English char not found");
    let jpn_glyph = jpn_glyph.expect("Japanese char not found");

    let mut eng_min_y = f32::INFINITY;
    let mut jpn_min_y = f32::INFINITY;

    if let egui::epaint::Primitive::Mesh(mesh) = &primitives[0].primitive {
        for v in &mesh.vertices {
            if v.pos.x >= eng_glyph.logical_rect().min.x
                && v.pos.x <= eng_glyph.logical_rect().max.x
            {
                eng_min_y = eng_min_y.min(v.pos.y);
            }
            if v.pos.x >= jpn_glyph.logical_rect().min.x
                && v.pos.x <= jpn_glyph.logical_rect().max.x
            {
                jpn_min_y = jpn_min_y.min(v.pos.y);
            }
        }
    }

    let diff = (eng_min_y - jpn_min_y).abs();
    assert!(
        diff <= 1.5,
        "\u{30ac}\u{30bf}\u{30c4}\u{30ad} (Jitter) in Monospace visual mesh: English 'c' y={} vs Japanese '\u{5fa9}' y={} (Diff: {})",
        eng_min_y,
        jpn_min_y,
        diff
    );
}
