use super::{ColorEntry, ColorGroup};
use crate::settings::tabs::types::ColorPropType;

pub(super) fn preview_settings(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorGroup> {
    vec![(None, preview_colors(messages))]
}

fn preview_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    let mut colors = preview_rgb_colors(messages);
    colors.push((
        messages.hover_line_background.clone(),
        ColorPropType::Rgba(
            |c| c.preview.hover_line_background,
            |c, r| c.preview.hover_line_background = r,
        ),
    ));
    colors
}

fn preview_rgb_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    vec![
        (
            messages.preview_background.clone(),
            ColorPropType::Rgb(|c| c.preview.background, |c, r| c.preview.background = r),
        ),
        (
            messages.preview_text.clone(),
            ColorPropType::Rgb(|c| c.preview.text, |c, r| c.preview.text = r),
        ),
        (
            messages.warning_text.clone(),
            ColorPropType::Rgb(
                |c| c.preview.warning_text,
                |c, r| c.preview.warning_text = r,
            ),
        ),
        (
            messages.highlight.clone(),
            ColorPropType::Rgb(|c| c.preview.selection, |c, r| c.preview.selection = r),
        ),
        (
            messages.border.clone(),
            ColorPropType::Rgb(|c| c.preview.border, |c, r| c.preview.border = r),
        ),
    ]
}
