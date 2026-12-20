use eframe::egui;

type Diagnostic = katana_markdown_linter::rules::markdown::MarkdownDiagnostic;
type Diagnostics = [Diagnostic];

pub(crate) struct DiagnosticsHoverOps;

impl DiagnosticsHoverOps {
    pub(crate) fn draw_wave(
        ui: &mut egui::Ui,
        min_x: f32,
        max_x: f32,
        y_mid: f32,
        color: egui::Color32,
    ) {
        let (mut points, mut x, mut up) = (vec![], min_x, true);
        const AMPLITUDE: f32 = 1.5;
        const PERIOD: f32 = 4.0;

        while x < max_x {
            points.push(egui::pos2(
                x,
                y_mid + if up { -AMPLITUDE } else { AMPLITUDE },
            ));
            x += PERIOD;
            up = !up;
        }
        if points.last().is_some_and(|l| l.x < max_x) {
            points.push(egui::pos2(
                max_x,
                y_mid + if up { -AMPLITUDE } else { AMPLITUDE },
            ));
        }
        ui.painter()
            .add(egui::Shape::Path(egui::epaint::PathShape::line(
                points,
                egui::Stroke::new(1.0, color),
            )));
    }

    pub(crate) fn show_hover_ui(
        ui: &mut egui::Ui,
        diag: &Diagnostic,
        meta: &katana_markdown_linter::rules::markdown::OfficialRuleMeta,
        all_diagnostics: &Diagnostics,
        content: &str,
        action: &mut crate::app_state::AppAction,
    ) {
        /* WHY: Collect all diagnostics on the same line (including the hovered one) so
         * we can render a complete list instead of just the first-hit diagnostic.
         * The hovered `diag` is always rendered first (primary), followed by any
         * additional same-line diagnostics as secondary sections. */
        let same_line_others = Self::same_line_diagnostics(diag, all_diagnostics);

        /* WHY: Primary diagnostic section */
        Self::show_single_diagnostic_ui(ui, diag, meta, all_diagnostics, content, action);

        Self::show_secondary_diagnostics(ui, same_line_others, all_diagnostics, content, action);
    }

    fn show_secondary_diagnostics(
        ui: &mut egui::Ui,
        diagnostics: Vec<&Diagnostic>,
        all_diagnostics: &Diagnostics,
        content: &str,
        action: &mut crate::app_state::AppAction,
    ) {
        for other in diagnostics {
            if let Some(other_meta) = other.official_meta.as_ref() {
                ui.separator();
                Self::show_single_diagnostic_ui(
                    ui,
                    other,
                    other_meta,
                    all_diagnostics,
                    content,
                    action,
                );
            }
        }
    }

    fn same_line_diagnostics<'a>(
        diag: &Diagnostic,
        all_diagnostics: &'a Diagnostics,
    ) -> Vec<&'a Diagnostic> {
        all_diagnostics
            .iter()
            .filter(|other| {
                other.range.start_line == diag.range.start_line
                    && other.rule_id != diag.rule_id
                    && other.official_meta.is_some()
            })
            .collect()
    }

    pub(crate) fn show_single_diagnostic_ui(
        ui: &mut egui::Ui,
        diag: &Diagnostic,
        meta: &katana_markdown_linter::rules::markdown::OfficialRuleMeta,
        all_diagnostics: &Diagnostics,
        content: &str,
        action: &mut crate::app_state::AppAction,
    ) {
        let sev_text = format!("{:?}", diag.severity);
        let label_text = format!("[{}] {} ({})", sev_text, diag.rule_id, meta.title);
        ui.label(egui::RichText::new(label_text).strong());
        ui.label(crate::linter_bridge::MarkdownLinterBridgeOps::diagnostic_message(diag));
        Self::show_fix_actions(ui, diag, all_diagnostics, content, action);
        Self::show_docs_link(ui, meta, action);
    }

    fn show_fix_actions(
        ui: &mut egui::Ui,
        diag: &Diagnostic,
        all_diagnostics: &Diagnostics,
        content: &str,
        action: &mut crate::app_state::AppAction,
    ) {
        if !crate::linter_bridge::MarkdownLinterBridgeOps::has_applicable_fix_for_content(
            diag,
            Some(content),
        ) {
            return;
        }
        /* WHY: allow(horizontal_layout) */
        ui.horizontal(|ui| {
            let linter_msgs = &crate::i18n::I18nOps::get().linter;
            if ui.button(&linter_msgs.fix).clicked() {
                *action = crate::app_state::AppAction::ApplyLintFixes(vec![
                    diag.fix_info.clone().unwrap(),
                ]);
                ui.close();
            }
            if ui.button(&linter_msgs.fix_all).clicked() {
                *action = Self::fix_all(all_diagnostics, content);
                ui.close();
            }
        });
    }

    fn fix_all(all_diagnostics: &Diagnostics, content: &str) -> crate::app_state::AppAction {
        let fixes = all_diagnostics
            .iter()
            .filter(|diagnostic| {
                crate::linter_bridge::MarkdownLinterBridgeOps::has_applicable_fix_for_content(
                    diagnostic,
                    Some(content),
                )
            })
            .filter_map(|diagnostic| diagnostic.fix_info.clone())
            .collect();
        crate::app_state::AppAction::ApplyLintFixes(fixes)
    }

    fn show_docs_link(
        ui: &mut egui::Ui,
        meta: &katana_markdown_linter::rules::markdown::OfficialRuleMeta,
        action: &mut crate::app_state::AppAction,
    ) {
        if ui
            .link(format!(
                "{} - {}",
                crate::i18n::I18nOps::get().linter.docs,
                meta.code
            ))
            .clicked()
        {
            *action = crate::app_state::AppAction::OpenLinterDoc(
                meta.code.to_string(),
                meta.docs_url.to_string(),
            );
            ui.close();
        }
    }
}
