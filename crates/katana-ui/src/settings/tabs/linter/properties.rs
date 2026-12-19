use super::properties_helpers::PropertiesHelpersOps;
use eframe::egui;
use katana_markdown_linter::rules::markdown::{
    OfficialRuleMeta, RuleProperty, RulePropertyType, config::MarkdownLintConfig,
};

pub(super) struct RulePropertiesOps;

impl RulePropertiesOps {
    pub(super) fn render_string_array_property(
        ui: &mut egui::Ui,
        meta: &katana_markdown_linter::rules::markdown::OfficialRuleMeta,
        prop: &katana_markdown_linter::rules::markdown::RuleProperty,
        config: &mut katana_markdown_linter::rules::markdown::config::MarkdownLintConfig,
        target_path: &std::path::Path,
    ) {
        let mut current_arr: Vec<String> = config
            .get_rule_property(meta.code, prop.key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(|| serde_json::from_str(prop.default_value).unwrap_or_default());

        let mut changed = false;

        crate::widgets::Accordion::new(
            ui.id().with(format!("{}_{}_arr", meta.code, prop.key)),
            prop.key.to_string(),
            |ui| {
                changed = crate::settings::tabs::LayoutTabOps::render_string_list_editor(
                    ui,
                    &mut current_arr,
                );
            },
        )
        .show(ui);

        if changed {
            let Ok(json_val) = serde_json::to_value(&current_arr) else {
                return;
            };
            PropertiesHelpersOps::save_property(ui, meta, prop, json_val, config, target_path);
        }
    }

    pub(super) fn render_singleline_property(
        ui: &mut egui::Ui,
        meta: &katana_markdown_linter::rules::markdown::OfficialRuleMeta,
        prop: &katana_markdown_linter::rules::markdown::RuleProperty,
        config: &mut katana_markdown_linter::rules::markdown::config::MarkdownLintConfig,
        target_path: &std::path::Path,
    ) {
        if prop.prop_type == RulePropertyType::Boolean {
            if let Some(value) = Self::boolean(ui, meta, prop, config) {
                PropertiesHelpersOps::save_property(ui, meta, prop, value, config, target_path);
            }
            return;
        }
        let mut current_val = Self::value(meta, prop, config);
        crate::widgets::AlignCenter::new()
            .left(|ui| ui.label(prop.key))
            .right(|ui| {
                if Self::field(ui, meta, prop, &mut current_val) {
                    let json_val = serde_json::from_str::<serde_json::Value>(&current_val)
                        .unwrap_or(serde_json::Value::String(current_val));
                    PropertiesHelpersOps::save_property(
                        ui,
                        meta,
                        prop,
                        json_val,
                        config,
                        target_path,
                    );
                }
                ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())
            })
            .show(ui);
    }
    fn value(meta: &OfficialRuleMeta, prop: &RuleProperty, config: &MarkdownLintConfig) -> String {
        config
            .get_rule_property(meta.code, prop.key)
            .map(|v| {
                if let Some(s) = v.as_str() {
                    s.to_string()
                } else {
                    v.to_string()
                }
            })
            .unwrap_or_else(|| {
                let dv = prop.default_value;
                serde_json::from_str::<String>(dv).unwrap_or_else(|_| dv.to_string())
            })
    }
    fn boolean(
        ui: &mut egui::Ui,
        meta: &OfficialRuleMeta,
        prop: &RuleProperty,
        config: &MarkdownLintConfig,
    ) -> Option<serde_json::Value> {
        let mut checked = config
            .get_rule_property(meta.code, prop.key)
            .and_then(|v| v.as_bool())
            .unwrap_or_else(|| serde_json::from_str::<bool>(prop.default_value).unwrap_or(false));
        let mut changed_by_toggle = false;

        /* WHY: Use AlignCenter with interactive=true so the entire row acts like a
         * clickable native list item, and ToggleOps draws the toggle perfectly aligned to the right. */
        let row_response = crate::widgets::AlignCenter::new()
            .interactive(true)
            .left(|ui| ui.label(prop.key))
            .right(|ui| {
                if crate::widgets::ToggleOps::switch(ui, &mut checked).changed() {
                    changed_by_toggle = true;
                }
                ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())
            })
            .show(ui);

        if row_response.clicked() && !changed_by_toggle {
            checked = !checked;
            changed_by_toggle = true;
        }
        changed_by_toggle.then_some(serde_json::Value::Bool(checked))
    }
    fn field(
        ui: &mut egui::Ui,
        meta: &OfficialRuleMeta,
        prop: &RuleProperty,
        current_val: &mut String,
    ) -> bool {
        if let RulePropertyType::Enum(opts) = prop.prop_type {
            const MAX_TOGGLE_OPTIONS: usize = 3;
            if opts.len() <= MAX_TOGGLE_OPTIONS {
                let toggle = crate::widgets::SegmentedStringToggle::new(
                    format!("{}_{}_seg", meta.code, prop.key),
                    opts,
                    current_val,
                );
                ui.add(toggle).changed()
            } else {
                super::properties_combobox::RulePropertyComboboxOps::render(
                    ui,
                    &format!("{}_{}_combo", meta.code, prop.key),
                    opts,
                    current_val,
                )
            }
        } else {
            const SINGLELINE_TEXT_WIDTH: f32 = 120.0;
            ui.add(egui::TextEdit::singleline(current_val).desired_width(SINGLELINE_TEXT_WIDTH))
                .lost_focus()
        }
    }
}
