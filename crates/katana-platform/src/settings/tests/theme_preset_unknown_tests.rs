use super::{SettingsDefaultOps, ThemePreset};

#[test]
fn test_select_preset_for_mode_unknown() {
    assert_eq!(
        SettingsDefaultOps::select_preset_for_mode(None),
        ThemePreset::KatanaDark
    );
}
