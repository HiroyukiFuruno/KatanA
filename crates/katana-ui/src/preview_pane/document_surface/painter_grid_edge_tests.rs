#[test]
fn grid_text_honors_canonically_equivalent_registered_family() {
    let context = crate::test_ui::Context::default();
    let mut definitions = egui::FontDefinitions::default();
    let registered = egui::FontFamily::Name("École".into());
    let proportional = definitions.families[&egui::FontFamily::Proportional].clone();
    definitions
        .families
        .insert(registered.clone(), proportional);
    context.set_fonts(definitions);

    let mut cell = grid_cell();
    cell.appearance.font_family = "E\u{301}cole".to_owned();
    let galleys = paint_and_galleys(&context, &cell);

    assert_eq!(galleys[0].job.sections[0].format.font_id.family, registered);
}

#[test]
fn grid_text_keeps_existing_fallback_for_unregistered_families() {
    let context = crate::test_ui::Context::default();
    for (name, expected) in [
        ("Uninstalled Office Sans", egui::FontFamily::Proportional),
        ("Uninstalled Office Mono", egui::FontFamily::Monospace),
    ] {
        let mut cell = grid_cell();
        cell.appearance.font_family = name.to_owned();
        let galleys = paint_and_galleys(&context, &cell);
        assert_eq!(galleys[0].job.sections[0].format.font_id.family, expected);
    }
}

#[test]
fn grid_text_covers_alignment_font_decoration_wrap_and_visibility() {
    let context = crate::test_ui::Context::default();
    context.run_ui(egui::RawInput::default(), |ui| {
        paint_empty_and_normal(ui);
        paint_alignment_cases(ui);
    });

    assert_eq!(
        super::horizontal_alignment(DocumentGridHorizontalAlignment::Right),
        egui::Align::RIGHT
    );
    assert_eq!(
        super::horizontal_alignment(DocumentGridHorizontalAlignment::Center),
        egui::Align::Center
    );
    assert_eq!(
        super::horizontal_alignment(DocumentGridHorizontalAlignment::Left),
        egui::Align::LEFT
    );
}

fn paint_empty_and_normal(ui: &egui::Ui) {
    let mut empty = grid_cell();
    empty.text.clear();
    paint_grid(ui, &empty);
    paint_grid(ui, &grid_cell());
}

fn paint_alignment_cases(ui: &egui::Ui) {
    for (horizontal, vertical) in [
        (
            DocumentGridHorizontalAlignment::Right,
            DocumentGridVerticalAlignment::Top,
        ),
        (
            DocumentGridHorizontalAlignment::Center,
            DocumentGridVerticalAlignment::Center,
        ),
        (
            DocumentGridHorizontalAlignment::Justify,
            DocumentGridVerticalAlignment::Bottom,
        ),
        (
            DocumentGridHorizontalAlignment::Distributed,
            DocumentGridVerticalAlignment::Distributed,
        ),
    ] {
        paint_styled_cell(ui, horizontal, vertical);
    }
}

fn paint_styled_cell(
    ui: &egui::Ui,
    horizontal: DocumentGridHorizontalAlignment,
    vertical: DocumentGridVerticalAlignment,
) {
    let mut cell = grid_cell();
    cell.appearance.horizontal_alignment = horizontal;
    cell.appearance.vertical_alignment = vertical;
    cell.appearance.font_family = "Consolas Mono".to_owned();
    cell.appearance.font_size_px = 0;
    cell.appearance.text_color = Some("invalid".to_owned());
    cell.appearance.bold = true;
    cell.appearance.italic = true;
    cell.appearance.underline = true;
    cell.appearance.strike = true;
    cell.appearance.wrap_text = true;
    paint_grid(ui, &cell);
}

fn paint_grid(ui: &egui::Ui, cell: &katana_document_viewer::DocumentGridCell) {
    let mut frame = grid_surface();
    frame.cells[0] = cell.clone();
    super::super::painter_grid_style::paint_grid(
        ui,
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(TEXT_RECT_WIDTH, TEXT_RECT_HEIGHT),
        ),
        &frame,
        None,
    );
}

fn paint_and_galleys(
    context: &crate::test_ui::Context,
    cell: &katana_document_viewer::DocumentGridCell,
) -> Vec<std::sync::Arc<egui::Galley>> {
    let output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(TEXT_RECT_WIDTH, TEXT_RECT_HEIGHT),
            )),
            ..Default::default()
        },
        |ui| paint_grid(ui, cell),
    );
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.clone()),
            _ => None,
        })
        .collect()
}
