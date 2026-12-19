use super::{is_markdown_path, paint_split_background};
use eframe::egui;

#[test]
fn split_background_uses_explorer_window_role_only_for_markdown() {
    assert!(is_markdown_path(std::path::Path::new("notes.MD")));
    assert!(is_markdown_path(std::path::Path::new("notes.markdown")));
    assert!(!is_markdown_path(std::path::Path::new("notes.html")));

    let ctx = egui::Context::default();
    for preset in katana_platform::theme::ThemePreset::builtins() {
        let colors = preset.colors();
        let visuals = crate::theme_bridge::ThemeBridgeOps::visuals_from_theme(&colors);
        let mut style = (*ctx.global_style()).clone();
        style.visuals = visuals.clone();

        /* WHY: 実際のExplorerPanelと同じ背景色の役割を全テーマで維持する。 */
        let explorer_fill =
            crate::views::panels::explorer::panel::ExplorerPanel::frame(&style).fill;
        assert_eq!(
            explorer_fill,
            visuals.window_fill,
            "Explorer window role changed for {}",
            preset.display_name()
        );

        ctx.set_global_style(style);
        assert_markdown(&ctx, explorer_fill, &visuals, preset.display_name());
        assert_other(&ctx, explorer_fill, preset.display_name());
    }
}
fn assert_markdown(
    ctx: &egui::Context,
    explorer_fill: egui::Color32,
    visuals: &egui::Visuals,
    name: &str,
) {
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        paint_split_background(ui, true);
    });
    assert!(
        output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect) if rect.fill == explorer_fill
        )),
        "Markdown split did not paint the Explorer fill for {}",
        name
    );
    if visuals.window_fill != visuals.panel_fill {
        assert!(
            !output.shapes.iter().any(|shape| matches!(
                &shape.shape,
                egui::Shape::Rect(rect) if rect.fill == visuals.panel_fill
            )),
            "Markdown split used panel_fill for {}",
            name
        );
    }
    output.textures_delta.clear();
}
fn assert_other(ctx: &egui::Context, explorer_fill: egui::Color32, name: &str) {
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        paint_split_background(ui, false);
    });
    assert!(
        !output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect) if rect.fill == explorer_fill
        )),
        "non-Markdown split unexpectedly painted Explorer fill for {}",
        name
    );
    output.textures_delta.clear();
}
