use crate::settings::tabs::types::*;

pub(super) type ColorSection = (String, Vec<ColorGroup>);
type ColorGroup = (Option<String>, Vec<ColorEntry>);
type ColorEntry = (String, ColorPropType);

mod code;
use code::code_settings;
mod preview;
use preview::preview_settings;

pub(super) fn build_color_sections(
    messages: &crate::i18n::SettingsColorMessages,
) -> Vec<ColorSection> {
    vec![
        (messages.section_system.clone(), system_settings(messages)),
        (messages.section_code.clone(), code_settings(messages)),
        (messages.section_preview.clone(), preview_settings(messages)),
    ]
}

fn system_settings(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorGroup> {
    vec![
        (
            Some(messages.group_basic.clone()),
            system_basic_colors(messages),
        ),
        (
            Some(messages.group_text.clone()),
            system_text_colors(messages),
        ),
        (
            Some(messages.group_ui_elements.clone()),
            system_ui_colors(messages),
        ),
    ]
}

fn system_basic_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    vec![
        (
            messages.background.clone(),
            ColorPropType::Rgb(|c| c.system.background, |c, r| c.system.background = r),
        ),
        (
            messages.panel_background.clone(),
            ColorPropType::Rgb(
                |c| c.system.panel_background,
                |c, r| c.system.panel_background = r,
            ),
        ),
    ]
}

fn system_text_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    vec![
        (
            messages.text.clone(),
            ColorPropType::Rgb(|c| c.system.text, |c, r| c.system.text = r),
        ),
        (
            messages.text_secondary.clone(),
            ColorPropType::Rgb(
                |c| c.system.text_secondary,
                |c, r| c.system.text_secondary = r,
            ),
        ),
        (
            messages.success_text.clone(),
            ColorPropType::Rgb(|c| c.system.success_text, |c, r| c.system.success_text = r),
        ),
        (
            messages.warning_text.clone(),
            ColorPropType::Rgb(|c| c.system.warning_text, |c, r| c.system.warning_text = r),
        ),
        (
            messages.error_text.clone(),
            ColorPropType::Rgb(|c| c.system.error_text, |c, r| c.system.error_text = r),
        ),
    ]
}

fn system_ui_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    let mut colors = system_ui_primary_colors(messages);
    colors.extend(system_ui_rgba_colors(messages));
    colors
}

fn system_ui_primary_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    vec![
        (
            messages.title_bar_text.clone(),
            ColorPropType::Rgb(
                |c| c.system.title_bar_text,
                |c, r| c.system.title_bar_text = r,
            ),
        ),
        (
            messages.file_tree_text.clone(),
            ColorPropType::Rgb(
                |c| c.system.file_tree_text,
                |c, r| c.system.file_tree_text = r,
            ),
        ),
        (
            messages.accent.clone(),
            ColorPropType::Rgb(|c| c.system.accent, |c, r| c.system.accent = r),
        ),
        (
            messages.selection.clone(),
            ColorPropType::Rgb(|c| c.system.selection, |c, r| c.system.selection = r),
        ),
        (
            messages.border.clone(),
            ColorPropType::Rgb(|c| c.system.border, |c, r| c.system.border = r),
        ),
    ]
}

fn system_ui_rgba_colors(messages: &crate::i18n::SettingsColorMessages) -> Vec<ColorEntry> {
    vec![
        (
            messages.button_background.clone(),
            ColorPropType::Rgba(
                |c| c.system.button_background,
                |c, r| c.system.button_background = r,
            ),
        ),
        (
            messages.button_active_background.clone(),
            ColorPropType::Rgba(
                |c| c.system.button_active_background,
                |c, r| c.system.button_active_background = r,
            ),
        ),
        (
            messages.active_file_highlight.clone(),
            ColorPropType::Rgba(
                |c| c.system.active_file_highlight,
                |c, r| c.system.active_file_highlight = r,
            ),
        ),
    ]
}
