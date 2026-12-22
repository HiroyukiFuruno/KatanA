use super::ThemeMode;

#[test]
fn test_theme_mode_to_theme_string() {
    assert_eq!(ThemeMode::Dark.to_theme_string(), "dark");
    assert_eq!(ThemeMode::Light.to_theme_string(), "light");
}
