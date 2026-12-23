#[test]
fn grid_text_skips_when_cell_is_too_small_for_text_area() {
    let context = crate::test_ui::Context::default();
    let output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(TOO_SMALL_RECT_WIDTH, TOO_SMALL_RECT_HEIGHT),
            )),
            ..Default::default()
        },
        |ui| {
            let rect = egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(TOO_SMALL_RECT_WIDTH, TOO_SMALL_RECT_HEIGHT),
            );
            super::paint_with_fonts(ui.painter(), rect, &grid_cell(), ui, 0.0, None);
        },
    );

    assert!(
        output
            .shapes
            .iter()
            .all(|shape| { !matches!(shape.shape, egui::Shape::Text(_)) })
    );
}

#[test]
fn grid_text_honors_registered_family_without_expanding_font_resources() {
    let context = crate::test_ui::Context::default();
    let mut definitions = egui::FontDefinitions::default();
    let registered = egui::FontFamily::Name("Office Fixture Sans".into());
    let proportional = definitions.families[&egui::FontFamily::Proportional].clone();
    definitions
        .families
        .insert(registered.clone(), proportional);
    let expected_data_count = definitions.font_data.len();
    let expected_family_count = definitions.families.len();
    context.set_fonts(definitions);
    for name in ["Office Fixture Sans", "office fixture sans"] {
        let mut cell = grid_cell();
        cell.appearance.font_family = name.to_owned();
        let galleys = paint_and_galleys(&context, &cell);
        assert_eq!(galleys[0].job.sections[0].format.font_id.family, registered);
        context.run_ui(egui::RawInput::default(), |ui| {
            ui.fonts(|fonts| {
                assert_eq!(fonts.definitions().font_data.len(), expected_data_count);
                assert_eq!(fonts.definitions().families.len(), expected_family_count);
            });
        });
    }
}
