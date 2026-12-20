/* WHY: Renders a complete icon override row. */
pub(crate) struct IconsTableRowOps;

type IconSettings = katana_platform::settings::types::icon::IconSettings;

struct RowValues {
    vendor: String,
    color: Option<katana_platform::theme::Rgba>,
    frame_color: Option<katana_platform::theme::Rgba>,
    changed: bool,
}

impl IconsTableRowOps {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_row(
        row: &mut egui_extras::TableRow<'_, '_>,
        state: &mut crate::app_state::AppState,
        icon: &crate::icon::Icon,
        icon_settings: &mut IconSettings,
        settings_changed: &mut bool,
    ) {
        let icon_name = icon.name();
        Self::render_name(row, icon_name);
        let mut values = Self::load_values(icon_settings, icon_name);
        Self::render_editors(
            row,
            state,
            icon,
            icon_settings.colorful_vendor_icons,
            &mut values,
        );
        Self::apply_values(icon_settings, icon_name, values, settings_changed);
    }

    fn render_name(row: &mut egui_extras::TableRow<'_, '_>, icon_name: &str) {
        row.col(|ui| {
            let display_name = icon_name.rsplit('/').next().unwrap_or(icon_name);
            ui.label(display_name);
        });
    }

    fn load_values(settings: &IconSettings, icon_name: &str) -> RowValues {
        let override_ = settings.active_overrides.get(icon_name);
        RowValues {
            vendor: override_
                .and_then(|item| item.vendor.clone())
                .unwrap_or_else(|| "default".to_string()),
            color: override_.and_then(|item| item.color),
            frame_color: override_.and_then(|item| item.frame_color),
            changed: false,
        }
    }

    fn render_editors(
        row: &mut egui_extras::TableRow<'_, '_>,
        state: &crate::app_state::AppState,
        icon: &crate::icon::Icon,
        colorful: bool,
        values: &mut RowValues,
    ) {
        Self::render_override_editors(row, icon, colorful, values);
        Self::render_preview_editor(row, state, icon, colorful, values);
    }

    fn render_override_editors(
        row: &mut egui_extras::TableRow<'_, '_>,
        icon: &crate::icon::Icon,
        colorful: bool,
        values: &mut RowValues,
    ) {
        row.col(|ui| {
            super::row::IconsRowOps::render_vendor_col(
                ui,
                icon.name(),
                &mut values.vendor,
                &mut values.changed,
            )
        });
        row.col(|ui| {
            super::row::IconsRowOps::render_color_col(
                ui,
                &mut values.color,
                &mut values.changed,
                colorful,
            )
        });
        row.col(|ui| {
            super::row::IconsRowOps::render_frame_color_col(
                ui,
                &mut values.frame_color,
                &mut values.changed,
                colorful,
            )
        });
    }

    fn render_preview_editor(
        row: &mut egui_extras::TableRow<'_, '_>,
        state: &crate::app_state::AppState,
        icon: &crate::icon::Icon,
        colorful: bool,
        values: &RowValues,
    ) {
        row.col(|ui| {
            super::row::IconsRowOps::render_preview_col(
                ui,
                state,
                icon,
                &values.vendor,
                &values.color,
                &values.frame_color,
                colorful,
            )
        });
    }

    fn apply_values(
        settings: &mut IconSettings,
        icon_name: &str,
        values: RowValues,
        settings_changed: &mut bool,
    ) {
        if !values.changed {
            return;
        }
        *settings_changed = true;
        let override_ = settings
            .active_overrides
            .entry(icon_name.to_string())
            .or_insert_with(|| katana_platform::settings::types::icon::IconOverride {
                vendor: None,
                color: None,
                frame_color: None,
            });
        override_.vendor = (values.vendor != "default").then_some(values.vendor);
        override_.color = values.color;
        override_.frame_color = values.frame_color;
        if override_.vendor.is_none()
            && override_.color.is_none()
            && override_.frame_color.is_none()
        {
            settings.active_overrides.remove(icon_name);
        }
        settings.active_preset = None;
        settings.preset_state.mark_modified();
        settings
            .preset_state
            .sync_user_preset_names(settings.custom_presets.iter().map(|preset| &preset.name));
    }
}
