use super::{ColorEntry, ColorGroup};
use crate::settings::tabs::types::ColorPropType;

pub(super) fn code_settings(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorGroup> {
    vec![(None, code_colors(messages))]
}

fn code_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    let mut colors = code_base_colors(messages);
    colors.extend(code_overlay_colors(messages));
    colors
}

fn code_base_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    vec![
        (
            messages.code_background.clone(),
            ColorPropType::Rgb(|c| c.code.background, |c, r| c.code.background = r),
        ),
        (
            messages.code_text.clone(),
            ColorPropType::Rgb(|c| c.code.text, |c, r| c.code.text = r),
        ),
        (
            messages.highlight.clone(),
            ColorPropType::Rgb(|c| c.code.selection, |c, r| c.code.selection = r),
        ),
        (
            messages.line_number_text.clone(),
            ColorPropType::Rgb(
                |c| c.code.line_number_text,
                |c, r| c.code.line_number_text = r,
            ),
        ),
        (
            messages.line_number_active_text.clone(),
            ColorPropType::Rgb(
                |c| c.code.line_number_active_text,
                |c, r| c.code.line_number_active_text = r,
            ),
        ),
    ]
}

fn code_overlay_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    vec![
        (
            messages.current_line_background.clone(),
            ColorPropType::Rgba(
                |c| c.code.current_line_background,
                |c, r| c.code.current_line_background = r,
            ),
        ),
        (
            messages.hover_line_background.clone(),
            ColorPropType::Rgba(
                |c| c.code.hover_line_background,
                |c, r| c.code.hover_line_background = r,
            ),
        ),
        (
            messages.search_match.clone(),
            ColorPropType::Rgba(|c| c.code.search_match, |c, r| c.code.search_match = r),
        ),
        (
            messages.search_active.clone(),
            ColorPropType::Rgba(|c| c.code.search_active, |c, r| c.code.search_active = r),
        ),
    ]
}
