use crate::theme_bridge::ThemeBridgeOps;
use katana_platform::theme::Rgba;

/* WHY: Operations for rendering a single row in the icon override table. */
pub(crate) struct IconsRowOps;

impl IconsRowOps {
    /* WHY: Renders the vendor selection column for an icon. */
    pub(crate) fn render_vendor_col(
        ui: &mut egui::Ui,
        icon_name: &str,
        current_vendor: &mut String,
        settings_changed: &mut bool,
    ) {
        crate::widgets::StyledComboBox::new(
            &format!("vendor_{}", icon_name),
            current_vendor.clone(),
        )
        .accessible_label(icon_name)
        .show(ui, |ui| {
            Self::render_default_vendor(ui, current_vendor, settings_changed);
            Self::render_pack_vendors(ui, current_vendor, settings_changed);
        });
    }

    fn render_default_vendor(
        ui: &mut egui::Ui,
        current_vendor: &mut String,
        settings_changed: &mut bool,
    ) {
        let is_selected = current_vendor == "default";
        let label = crate::i18n::I18nOps::get()
            .settings
            .icons
            .revert_default
            .clone();
        if ui
            .add(egui::Button::selectable(is_selected, label).frame_when_inactive(true))
            .clicked()
        {
            *current_vendor = "default".to_string();
            *settings_changed = true;
        }
    }

    fn render_pack_vendors(
        ui: &mut egui::Ui,
        current_vendor: &mut String,
        settings_changed: &mut bool,
    ) {
        for pack in crate::icon::AVAILABLE_PACKS {
            let pack_id = pack.manifest().id.to_string();
            let is_selected = *current_vendor == pack_id;
            if ui
                .add(
                    egui::Button::selectable(is_selected, pack_id.clone())
                        .frame_when_inactive(true),
                )
                .clicked()
            {
                *current_vendor = pack_id;
                *settings_changed = true;
            }
        }
    }

    /* WHY: Renders the color picker column for an icon. Delegate to IconsColorsOps. */
    pub(crate) fn render_color_col(
        ui: &mut egui::Ui,
        current_color: &mut Option<Rgba>,
        settings_changed: &mut bool,
        colorful_vendor_icons: bool,
    ) {
        crate::settings::tabs::icons::colors::IconsColorsOps::render_color_col(
            ui,
            current_color,
            settings_changed,
            colorful_vendor_icons,
        );
    }

    /* WHY: Renders the frame/border color picker column for an icon. Delegate to IconsColorsOps. */
    pub(crate) fn render_frame_color_col(
        ui: &mut egui::Ui,
        current_frame_color: &mut Option<Rgba>,
        settings_changed: &mut bool,
        colorful_vendor_icons: bool,
    ) {
        crate::settings::tabs::icons::colors::IconsColorsOps::render_frame_color_col(
            ui,
            current_frame_color,
            settings_changed,
            colorful_vendor_icons,
        );
    }

    /* WHY: Renders the resulting preview icon with all overrides applied. */
    pub(crate) fn render_preview_col(
        ui: &mut egui::Ui,
        state: &crate::app_state::AppState,
        icon: &crate::icon::Icon,
        current_vendor: &str,
        current_color: &Option<Rgba>,
        current_frame_color: &Option<Rgba>,
        colorful_vendor_icons: bool,
    ) {
        /* WHY: For preview, we manually apply the color */
        let apply_vendor = if current_vendor != "default" {
            current_vendor
        } else {
            &state.config.settings.settings().theme.icon_pack
        };

        let color =
            Self::preview_color(ui, icon, current_color, apply_vendor, colorful_vendor_icons);

        let icon_bg = if ui.visuals().dark_mode {
            crate::theme_bridge::TRANSPARENT
        } else {
            crate::theme_bridge::ThemeBridgeOps::light_mode_icon_bg()
        };
        let button = Self::preview_button(
            icon,
            color,
            icon_bg,
            current_frame_color,
            colorful_vendor_icons,
        );
        let response = ui.add(button);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::accesskit::Role::Button, ui.is_enabled(), icon.name())
        });
    }

    fn preview_color(
        ui: &egui::Ui,
        icon: &crate::icon::Icon,
        current_color: &Option<Rgba>,
        apply_vendor: &str,
        colorful_vendor_icons: bool,
    ) -> egui::Color32 {
        let fallback = ui.visuals().text_color();
        if !colorful_vendor_icons {
            return fallback;
        }
        current_color
            .map(ThemeBridgeOps::rgba_to_color32)
            .or_else(|| icon.vendor_default_color(apply_vendor, ui.visuals().dark_mode))
            .unwrap_or(fallback)
    }

    fn preview_button(
        icon: &crate::icon::Icon,
        color: egui::Color32,
        icon_bg: egui::Color32,
        frame_color: &Option<Rgba>,
        colorful_vendor_icons: bool,
    ) -> egui::Button<'static> {
        let image = icon.image(crate::icon::IconSize::Large);
        let mut button = egui::Button::image(image.tint(color))
            .frame(false)
            .fill(icon_bg);
        if let Some(rgba) = frame_color.filter(|_| colorful_vendor_icons) {
            button = button
                .frame(true)
                .fill(ThemeBridgeOps::rgba_to_color32(rgba));
        }
        button
    }
}
