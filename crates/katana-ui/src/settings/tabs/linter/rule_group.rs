use crate::settings::SETTINGS_TOGGLE_SPACING;
use eframe::egui;
use katana_markdown_linter::rules::markdown::{
    OfficialRuleMeta, RulePropertyType, config::MarkdownLintConfig,
};

pub(super) struct RuleGroupOps;

impl RuleGroupOps {
    pub(super) fn render_rule_group(
        ui: &mut egui::Ui,
        rule: &dyn katana_markdown_linter::rules::markdown::MarkdownRule,
        config: &mut katana_markdown_linter::rules::markdown::config::MarkdownLintConfig,
        target_path: &std::path::Path,
        search_query: &str,
        force_open: Option<bool>,
    ) {
        if let Some(meta) = rule.official_meta() {
            if meta.properties.is_empty() {
                return;
            }
            let localized_description =
                crate::linter_bridge::MarkdownLinterBridgeOps::rule_description(&meta);
            if !Self::matches(&meta, &localized_description, search_query) {
                return;
            }
            ui.add_space(SETTINGS_TOGGLE_SPACING);
            let label_job = Self::label(ui, &meta, &localized_description);
            crate::widgets::Accordion::new(
                format!("linter_rule_accordion_{}", meta.code),
                label_job,
                |ui| Self::properties(ui, &meta, config, target_path),
            )
            .default_open(true)
            .force_open(force_open)
            .show(ui);
        }
    }
    fn matches(meta: &OfficialRuleMeta, description: &str, query: &str) -> bool {
        let query = query.to_lowercase();
        query.is_empty()
            || [meta.code, meta.title, meta.description, description]
                .iter()
                .any(|text| text.to_lowercase().contains(&query))
    }
    fn label(
        ui: &egui::Ui,
        meta: &OfficialRuleMeta,
        localized_description: &str,
    ) -> egui::text::LayoutJob {
        let mut label_job = egui::text::LayoutJob::default();
        label_job.append(
            meta.code,
            0.0,
            egui::TextFormat {
                font_id: egui::TextStyle::Body.resolve(ui.style()),
                color: ui.visuals().strong_text_color(),
                ..Default::default()
            },
        );
        label_job.append(
            &format!("  {localized_description}"),
            0.0,
            egui::TextFormat {
                font_id: egui::TextStyle::Body.resolve(ui.style()),
                color: ui.visuals().weak_text_color(),
                ..Default::default()
            },
        );
        label_job
    }
    fn properties(
        ui: &mut egui::Ui,
        meta: &OfficialRuleMeta,
        config: &mut MarkdownLintConfig,
        target_path: &std::path::Path,
    ) {
        use super::properties::RulePropertiesOps;
        for prop in meta.properties {
            let render = match prop.prop_type {
                RulePropertyType::StringArray => RulePropertiesOps::render_string_array_property,
                _ => RulePropertiesOps::render_singleline_property,
            };
            render(ui, meta, prop, config, target_path);
            ui.add_space(2.0);
        }
    }
}
