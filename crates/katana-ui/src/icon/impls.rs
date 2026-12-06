use super::{Icon, IconRegistry, IconSize, pack};

impl IconSize {
    pub const SMALL: f32 = 12.0;
    pub const MEDIUM: f32 = 16.0;
    pub const LARGE: f32 = 20.0;

    pub const fn to_vec2(self) -> egui::Vec2 {
        match self {
            Self::Small => egui::vec2(Self::SMALL, Self::SMALL),
            Self::Medium => egui::vec2(Self::MEDIUM, Self::MEDIUM),
            Self::Large => egui::vec2(Self::LARGE, Self::LARGE),
        }
    }
}

impl Icon {
    /* WHY: Returns the absolute byte-URI for the icon SVG. */
    pub fn uri(&self) -> String {
        format!("bytes://icon/{}.svg", self.name())
    }

    /* WHY: Returns an egui::Image for the icon at the given size. */
    pub fn image(&self, size: IconSize) -> egui::Image<'static> {
        egui::Image::new(self.uri())
            .fit_to_exact_size(size.to_vec2())
            .maintain_aspect_ratio(false)
    }

    /* WHY: Returns the default color for a specific vendor's icon pack. */
    pub fn vendor_default_color(&self, vendor: &str, is_dark: bool) -> Option<egui::Color32> {
        /* WHY: Do not apply colorful defaults to Katana itself by default, only third-party vendors. */
        if vendor == "katana" || vendor.is_empty() {
            return None;
        }

        /* WHY: Provide semantic colors for specific functional icons. */
        let (dark_hex, light_hex) = match self {
            /* WHY: Destructive / Error / Remove */
            Self::Error | Self::Remove | Self::Minus | Self::Close | Self::CloseModal => {
                ("#FF6B6B", "#DC3545")
            }
            /* WHY: Warning / Folders */
            Self::Warning | Self::FolderOpen | Self::FolderClosed | Self::FolderPlus => {
                ("#FFD166", "#FFC107")
            }
            /* WHY: Success / Add */
            Self::Success | Self::Plus | Self::FilePlus => ("#06D6A0", "#198754"),
            /* WHY: Info / Systems / Files */
            Self::Info | Self::Document | Self::Markdown | Self::Explorer => ("#118AB2", "#0D6EFD"),
            /* WHY: Default fallback for vendor icons: Let them remain monochrome */
            _ => return None,
        };
        let hex = if is_dark { dark_hex } else { light_hex };

        egui::Color32::from_hex(hex).ok()
    }

    /* WHY: Returns a theme-aware and potentially tinted egui::Image for the icon. */
    pub fn ui_image(&self, ui: &egui::Ui, size: IconSize) -> egui::Image<'static> {
        let image = self.image(size);
        if IconRegistry::get_render_policy(ui.ctx()) == pack::RenderPolicy::TintedMonochrome {
            let overrides = IconRegistry::get_active_overrides(ui.ctx());
            let icon_ov = overrides.as_ref().and_then(|o| o.0.get(self.name()));
            let mut base_color = ui.visuals().text_color();

            if IconRegistry::is_colorful_vendor_icons(ui.ctx()) {
                /* WHY: Allow individual color overrides first (Only if colorful policy is enabled) */
                if let Some(rgba) = icon_ov.and_then(|ov| ov.color) {
                    return image.tint(crate::theme_bridge::ThemeBridgeOps::rgba_to_color32(rgba));
                }

                /* WHY: Fallback to colorful vendor checking */
                let default_pack = IconRegistry::get_default_pack_id(ui.ctx());
                let vendor = icon_ov
                    .and_then(|ov| ov.vendor.as_deref())
                    .unwrap_or_else(|| &default_pack);

                if let Some(c) = self.vendor_default_color(vendor, ui.visuals().dark_mode) {
                    base_color = c;
                }
            }
            image.tint(base_color)
        } else {
            image
        }
    }

    /* WHY: Returns an egui::Button with the icon and canonical background fill. */
    pub fn button(&self, ui: &egui::Ui, size: IconSize) -> egui::Button<'static> {
        let icon_bg = if ui.visuals().dark_mode {
            crate::theme_bridge::TRANSPARENT
        } else {
            crate::theme_bridge::ThemeBridgeOps::light_mode_icon_bg()
        };
        egui::Button::image(self.ui_image(ui, size)).fill(icon_bg)
    }

    /* WHY: Panel header icons should visually merge with the panel surface until hovered. */
    pub fn button_on_fill(
        &self,
        ui: &egui::Ui,
        size: IconSize,
        fill: egui::Color32,
    ) -> egui::Button<'static> {
        egui::Button::image(self.ui_image(ui, size)).fill(fill)
    }

    /* WHY: Like button, but applies selection_bg fill when selected is true. */
    pub fn selected_button(
        &self,
        ui: &egui::Ui,
        size: IconSize,
        selected: bool,
    ) -> egui::Button<'static> {
        let btn = self.button(ui, size);
        if selected {
            btn.fill(ui.visuals().selection.bg_fill)
        } else {
            btn
        }
    }

    /* WHY: Attempts to resolve a Katana icon from a standard emoji character. */
    pub fn try_from_emoji(emoji: char) -> Option<Self> {
        match emoji {
            '📄' => Some(Self::Document),
            '📝' => Some(Self::Markdown),
            '🕒' => Some(Self::Recent),
            '⚡' => Some(Self::Action),
            '🔄' => Some(Self::Refresh),
            '📌' => Some(Self::Pin),
            '⚠' => Some(Self::Warning),
            '🚀' => Some(Self::Rocket),
            '⬇' => Some(Self::Download),
            '⏳' => Some(Self::Hourglass),
            '✨' => Some(Self::Action),
            _ => None,
        }
    }

    /* WHY: Returns the canonical emoji representation for the icon. */
    pub fn as_char(&self) -> char {
        match self {
            Self::Plus => '➕',
            Self::Document => '📄',
            Self::Markdown => '📝',
            Self::Recent | Self::History => '🕒',
            Self::Action => '⚡',
            Self::Refresh => '🔄',
            Self::Pin => '📌',
            Self::Warning => '⚠',
            Self::Rocket => '🚀',
            Self::Download => '⬇',
            Self::Hourglass => '⏳',
            Self::Info => 'ℹ',
            Self::LightBulb => '💡',
            _ => ' ',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Icon;

    const COLOR_CASES: &[(&[Icon], &str, &str)] = &[
        (
            &[
                Icon::Error,
                Icon::Remove,
                Icon::Minus,
                Icon::Close,
                Icon::CloseModal,
            ],
            "#FF6B6B",
            "#DC3545",
        ),
        (
            &[
                Icon::Warning,
                Icon::FolderOpen,
                Icon::FolderClosed,
                Icon::FolderPlus,
            ],
            "#FFD166",
            "#FFC107",
        ),
        (
            &[Icon::Success, Icon::Plus, Icon::FilePlus],
            "#06D6A0",
            "#198754",
        ),
        (
            &[Icon::Info, Icon::Document, Icon::Markdown, Icon::Explorer],
            "#118AB2",
            "#0D6EFD",
        ),
    ];

    #[test]
    fn vendor_colors_preserve_all_categories_and_themes() {
        for (icons, dark, light) in COLOR_CASES {
            for icon in *icons {
                assert_eq!(
                    icon.vendor_default_color("external", true),
                    egui::Color32::from_hex(dark).ok()
                );
                assert_eq!(
                    icon.vendor_default_color("external", false),
                    egui::Color32::from_hex(light).ok()
                );
                assert_eq!(icon.vendor_default_color("katana", true), None);
                assert_eq!(icon.vendor_default_color("", false), None);
            }
        }
        assert_eq!(Icon::Recent.vendor_default_color("external", true), None);
    }
}
