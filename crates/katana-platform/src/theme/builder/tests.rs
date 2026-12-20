use super::*;

fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

#[test]
fn test_lighten() {
    let color = rgb(100, 100, 100);
    let lightened = ThemeOps::lighten(color, 50);
    assert_eq!(lightened.r, 150);
    assert_eq!(lightened.g, 150);
    assert_eq!(lightened.b, 150);

    let color2 = rgb(250, 250, 250);
    let lightened2 = ThemeOps::lighten(color2, 50);
    assert_eq!(lightened2.r, 255);
    assert_eq!(lightened2.g, 255);
    assert_eq!(lightened2.b, 255);
}

#[test]
fn test_darken() {
    let color = rgb(100, 100, 100);
    let darkened = ThemeOps::darken(color, 50);
    assert_eq!(darkened.r, 50);
    assert_eq!(darkened.g, 50);
    assert_eq!(darkened.b, 50);

    let color2 = rgb(10, 10, 10);
    let darkened2 = ThemeOps::darken(color2, 50);
    assert_eq!(darkened2.r, 0);
    assert_eq!(darkened2.g, 0);
    assert_eq!(darkened2.b, 0);
}

#[test]
fn test_to_rgba() {
    let color = rgb(100, 150, 200);
    let rgba = ThemeOps::to_rgba(color, 128);
    assert_eq!(rgba.r, 100);
    assert_eq!(rgba.g, 150);
    assert_eq!(rgba.b, 200);
    assert_eq!(rgba.a, 128);
}

#[test]
fn test_builder_dark_defaults() {
    let builder = ThemePresetBuilder::new(
        ThemeMode::Dark,
        rgb(30, 30, 30),
        rgb(200, 200, 200),
        rgb(100, 100, 255),
    );
    let preset = builder.build();
    assert_eq!(preset.mode, ThemeMode::Dark);
    assert_eq!(preset.system.background.r, 30);
    assert_eq!(preset.system.text.r, 200);
    assert_eq!(preset.system.accent.r, 100);
}

#[test]
fn test_builder_light_defaults() {
    let builder = ThemePresetBuilder::new(
        ThemeMode::Light,
        rgb(240, 240, 240),
        rgb(10, 10, 10),
        rgb(50, 50, 200),
    );
    let preset = builder.build();
    assert_eq!(preset.mode, ThemeMode::Light);
    assert_eq!(preset.system.background.r, 240);
    assert_eq!(preset.system.text.r, 10);
    assert_eq!(preset.system.accent.r, 50);
}

#[test]
fn test_builder_custom_colors() {
    let preset = ThemePresetBuilder::new(
        ThemeMode::Dark,
        rgb(30, 30, 30),
        rgb(200, 200, 200),
        rgb(100, 100, 255),
    )
    .with_panel_bg(rgb(40, 40, 40))
    .with_code_bg(rgb(20, 20, 20))
    .with_text_sec(rgb(150, 150, 150))
    .with_success(rgb(10, 200, 10))
    .with_warning(rgb(200, 200, 10))
    .with_error(rgb(200, 10, 10))
    .with_border(rgb(80, 80, 80))
    .with_selection(rgb(60, 60, 100))
    .build();

    assert_eq!(preset.system.panel_background.r, 40);
    assert_eq!(preset.code.background.r, 20);
    assert_eq!(preset.system.text_secondary.r, 150);
    assert_eq!(preset.system.success_text.r, 10);
    assert_eq!(preset.system.warning_text.r, 200);
    assert_eq!(preset.system.error_text.r, 200);
    assert_eq!(preset.system.border.r, 80);
    assert_eq!(preset.system.selection.r, 60);
}
