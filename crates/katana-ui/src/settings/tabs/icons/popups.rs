/* WHY: Operations for rendering icon-related popups and the preview grid. */
pub(crate) struct IconsPopupsOps;

mod save;

const ICON_SAVE_DIALOG_WIDTH: f32 = 400.0;
const ICON_SAVE_INPUT_WIDTH: f32 = 260.0;

impl IconsPopupsOps {
    /* WHY: Renders non-modal windows like the Preset Save dialog. */
    pub(crate) fn render(ui: &mut egui::Ui, state: &mut crate::app_state::AppState) {
        let i18n = crate::i18n::I18nOps::get();
        let show_save_dialog = ui.data(|d| {
            d.get_temp::<bool>(egui::Id::new("katana_icon_saving_preset"))
                .unwrap_or(false)
        });

        if show_save_dialog {
            Self::render_save_dialog(ui, state, i18n);
        }
    }

    fn render_save_dialog(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        i18n: &crate::i18n::I18nMessages,
    ) {
        let mut preset_name = ui.data(|data| {
            data.get_temp::<String>(egui::Id::new("katana_preset_name_input"))
                .unwrap_or_default()
        });
        let mut close_dialog = false;
        egui::Window::new(&i18n.settings.icons.save_preset)
            .collapsible(false)
            .resizable(false)
            .min_width(ICON_SAVE_DIALOG_WIDTH)
            .max_width(ICON_SAVE_DIALOG_WIDTH)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                Self::render_save_dialog_body(ui, state, i18n, &mut preset_name, &mut close_dialog)
            });
        Self::persist_save_dialog(ui, preset_name, close_dialog);
    }

    fn render_save_dialog_body(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        i18n: &crate::i18n::I18nMessages,
        preset_name: &mut String,
        close_dialog: &mut bool,
    ) {
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                ui.label(&i18n.settings.icons.preset_name);
                let response = ui.add(
                    egui::TextEdit::singleline(preset_name).desired_width(ICON_SAVE_INPUT_WIDTH),
                );
                response.widget_info(|| {
                    egui::WidgetInfo::text_edit(
                        ui.is_enabled(),
                        preset_name.clone(),
                        preset_name.clone(),
                        i18n.settings.icons.preset_name.clone(),
                    )
                });
                response.request_focus();
            })
            .show(ui);
        ui.add_space(crate::settings::SUBSECTION_SPACING);
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| save::render_buttons(ui, state, preset_name, close_dialog))
            .show(ui);
    }

    fn persist_save_dialog(ui: &mut egui::Ui, preset_name: String, close_dialog: bool) {
        if close_dialog {
            ui.data_mut(|data| data.insert_temp(egui::Id::new("katana_icon_saving_preset"), false));
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new("katana_preset_name_input"), String::new())
            });
        } else {
            ui.data_mut(|data| {
                data.insert_temp(egui::Id::new("katana_preset_name_input"), preset_name)
            });
        }
    }

    /* WHY: Renders a collapsible grid of all available icons grouped by vendor. */
    pub(crate) fn render_preview_grid(
        ui: &mut egui::Ui,
        icon_settings: &katana_platform::settings::types::icon::IconSettings,
        current_pack: &str,
    ) {
        let mut grouped_icons: std::collections::BTreeMap<String, Vec<&crate::icon::Icon>> =
            std::collections::BTreeMap::new();

        for icon in crate::icon::ALL_ICONS {
            let name = icon.name();
            if name.starts_with("../system/") {
                continue;
            }
            let vendor = if let Some(slash_idx) = name.find('/') {
                name[..slash_idx].to_string()
            } else {
                "katana".to_string()
            };
            let list = grouped_icons.entry(vendor).or_default();
            if !list.iter().any(|i| i.name() == name) {
                list.push(icon);
            }
        }

        for (vendor, icons) in grouped_icons {
            egui::CollapsingHeader::new(&vendor)
                .default_open(true)
                .show(ui, |ui| {
                    Self::render_vendor_icons(ui, icons, icon_settings, current_pack);
                });
        }
    }

    /* WHY: Renders a wrapping horizontal layout of icons for a specific vendor. */
    fn render_vendor_icons(
        ui: &mut egui::Ui,
        icons: Vec<&crate::icon::Icon>,
        icon_settings: &katana_platform::settings::types::icon::IconSettings,
        current_pack: &str,
    ) {
        /* WHY: allow(horizontal_layout) */
        ui.horizontal_wrapped(|ui| {
            const ITEM_SPACING: f32 = 16.0;
            ui.spacing_mut().item_spacing = egui::vec2(ITEM_SPACING, ITEM_SPACING);
            for icon in icons {
                Self::render_vendor_icon(ui, icon, icon_settings, current_pack);
            }
        });
    }

    fn render_vendor_icon(
        ui: &mut egui::Ui,
        icon: &crate::icon::Icon,
        icon_settings: &katana_platform::settings::types::icon::IconSettings,
        current_pack: &str,
    ) {
        use crate::theme_bridge::ThemeBridgeOps;
        let image = icon.image(crate::icon::IconSize::Large);
        let current_ov = icon_settings.active_overrides.get(icon.name());
        let current_color = current_ov.and_then(|override_| override_.color);
        let current_frame_color = current_ov.and_then(|override_| override_.frame_color);
        let mut color = ui.visuals().text_color();
        if icon_settings.colorful_vendor_icons {
            color = current_color
                .map(ThemeBridgeOps::rgba_to_color32)
                .or_else(|| icon.vendor_default_color(current_pack, ui.visuals().dark_mode))
                .unwrap_or(color);
        }
        let icon_bg = if ui.visuals().dark_mode {
            crate::theme_bridge::TRANSPARENT
        } else {
            ThemeBridgeOps::light_mode_icon_bg()
        };
        let mut button = egui::Button::image(image.tint(color))
            .frame(false)
            .fill(icon_bg);
        if let Some(rgba) = current_frame_color.filter(|_| icon_settings.colorful_vendor_icons) {
            button = button
                .frame(true)
                .fill(ThemeBridgeOps::rgba_to_color32(rgba));
        }
        ui.add(button).on_hover_text(icon.name());
    }
}
