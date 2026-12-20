use super::*;

const FULL_CHANNEL: u8 = 255;

#[test]
fn test_icon_settings_serialization() {
    let settings = IconSettings {
        custom_presets: vec![IconPreset {
            name: "My Preset".to_string(),
            overrides: preset_overrides(),
        }],
        active_preset: Some("My Preset".to_string()),
        active_overrides: active_overrides(),
        colorful_vendor_icons: true,
        preset_state: PresetState::user("My Preset"),
    };
    let json = serde_json::to_string(&settings).unwrap();
    let deserialized: IconSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(settings, deserialized);
    assert_eq!(
        deserialized.get_override("ui/settings").unwrap().color,
        Some(Rgba {
            r: FULL_CHANNEL,
            g: 0,
            b: 0,
            a: FULL_CHANNEL
        })
    );
}

#[test]
fn test_icon_override_hex_migration() {
    let ov: IconOverride =
        serde_json::from_str(r##"{ "vendor": "feather", "color_hex": "#FF000080" }"##).unwrap();
    assert_eq!(ov.vendor, Some("feather".to_string()));
    assert_eq!(
        ov.color,
        Some(Rgba {
            r: FULL_CHANNEL,
            g: 0,
            b: 0,
            a: 128
        })
    );
}

fn active_overrides() -> HashMap<String, IconOverride> {
    HashMap::from([(
        "ui/settings".to_string(),
        IconOverride {
            vendor: Some("feather".to_string()),
            color: Some(Rgba {
                r: FULL_CHANNEL,
                g: 0,
                b: 0,
                a: FULL_CHANNEL,
            }),
            frame_color: Some(Rgba {
                r: 0,
                g: FULL_CHANNEL,
                b: 0,
                a: FULL_CHANNEL,
            }),
        },
    )])
}

fn preset_overrides() -> HashMap<String, IconOverride> {
    HashMap::from([(
        "files/document".to_string(),
        IconOverride {
            vendor: Some("heroicons".to_string()),
            color: None,
            frame_color: None,
        },
    )])
}
