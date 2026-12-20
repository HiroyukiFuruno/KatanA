use crate::theme::palettes::*;
use crate::theme::preset::PresetColorData;
use crate::theme::types::{Rgb, ThemeMode, ThemeOps};

pub(crate) struct ThemePresetBuilder {
    pub(super) mode: ThemeMode,
    pub(super) background: Rgb,
    pub(super) text: Rgb,
    pub(super) accent: Rgb,
    pub(super) panel_background: Option<Rgb>,
    pub(super) code_background: Option<Rgb>,
    pub(super) text_secondary: Option<Rgb>,
    pub(super) success: Option<Rgb>,
    pub(super) warning: Option<Rgb>,
    pub(super) error: Option<Rgb>,
    pub(super) border: Option<Rgb>,
    pub(super) selection: Option<Rgb>,
}

impl ThemePresetBuilder {
    pub(crate) const fn new(mode: ThemeMode, background: Rgb, text: Rgb, accent: Rgb) -> Self {
        Self {
            mode,
            background,
            text,
            accent,
            panel_background: None,
            code_background: None,
            text_secondary: None,
            success: None,
            warning: None,
            error: None,
            border: None,
            selection: None,
        }
    }

    pub(crate) const fn with_panel_bg(mut self, c: Rgb) -> Self {
        self.panel_background = Some(c);
        self
    }
    pub(crate) const fn with_code_bg(mut self, c: Rgb) -> Self {
        self.code_background = Some(c);
        self
    }
    pub(crate) const fn with_text_sec(mut self, c: Rgb) -> Self {
        self.text_secondary = Some(c);
        self
    }
    pub(crate) const fn with_success(mut self, c: Rgb) -> Self {
        self.success = Some(c);
        self
    }
    pub(crate) const fn with_warning(mut self, c: Rgb) -> Self {
        self.warning = Some(c);
        self
    }
    pub(crate) const fn with_error(mut self, c: Rgb) -> Self {
        self.error = Some(c);
        self
    }
    pub(crate) const fn with_border(mut self, c: Rgb) -> Self {
        self.border = Some(c);
        self
    }
    pub(crate) const fn with_selection(mut self, c: Rgb) -> Self {
        self.selection = Some(c);
        self
    }

    const fn resolve_bg_and_text(&self, is_dark: bool) -> (Rgb, Rgb, Rgb) {
        let p_bg = match self.panel_background {
            Some(c) => c,
            None if is_dark => ThemeOps::darken(self.background, DEFAULT_PANEL_BG_DARKEN_DARK),
            None => ThemeOps::darken(self.background, DEFAULT_PANEL_BG_DARKEN_LIGHT),
        };
        let c_bg = match self.code_background {
            Some(c) => c,
            None if is_dark => ThemeOps::lighten(self.background, DEFAULT_CODE_BG_LIGHTEN_DARK),
            None => ThemeOps::darken(self.background, DEFAULT_CODE_BG_DARKEN_LIGHT),
        };
        let t_sec = match self.text_secondary {
            Some(c) => c,
            None if is_dark => ThemeOps::darken(self.text, DEFAULT_TEXT_SECONDARY_DARKEN),
            None => ThemeOps::lighten(self.text, DEFAULT_TEXT_SECONDARY_LIGHTEN),
        };
        (p_bg, c_bg, t_sec)
    }

    const fn resolve_accents(&self, is_dark: bool) -> (Rgb, Rgb, Rgb, Rgb, Rgb) {
        let border = match self.border {
            Some(c) => c,
            None if is_dark => ThemeOps::lighten(self.background, DEFAULT_BORDER_LIGHTEN),
            None => ThemeOps::darken(self.background, DEFAULT_BORDER_DARKEN),
        };
        let selection = match self.selection {
            Some(c) => c,
            None if is_dark => ThemeOps::lighten(self.background, DEFAULT_SELECTION_LIGHTEN),
            None => ThemeOps::darken(self.background, DEFAULT_SELECTION_DARKEN),
        };
        let success = match self.success {
            Some(c) => c,
            None if is_dark => DEFAULT_SUCCESS_DARK,
            None => DEFAULT_SUCCESS_LIGHT,
        };
        let warning = match self.warning {
            Some(c) => c,
            None if is_dark => DEFAULT_WARNING_DARK,
            None => DEFAULT_WARNING_LIGHT,
        };
        let error = match self.error {
            Some(c) => c,
            None if is_dark => DEFAULT_ERROR_DARK,
            None => DEFAULT_ERROR_LIGHT,
        };
        (border, selection, success, warning, error)
    }

    pub(crate) const fn build(self) -> PresetColorData {
        let is_dark = matches!(self.mode, ThemeMode::Dark);
        let (p_bg, c_bg, t_sec) = self.resolve_bg_and_text(is_dark);
        let (border, selection, success, warning, error) = self.resolve_accents(is_dark);

        PresetColorData {
            mode: self.mode,
            system: self.build_system(p_bg, t_sec, success, warning, error, border, selection),
            code: self.build_code(c_bg, t_sec, selection, is_dark),
            preview: self.build_preview(warning, border, selection),
        }
    }
}

#[cfg(test)]
mod tests;
