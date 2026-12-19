use super::{AppAction, DiagnosticsRendererOps, MarkdownDiagnostic};
use eframe::egui;
use katana_markdown_linter::rules::markdown::DiagnosticSeverity;
impl DiagnosticsRendererOps {
    pub(crate) fn show_diagnostic_row(
        ui: &mut egui::Ui,
        diag: &katana_markdown_linter::rules::markdown::MarkdownDiagnostic,
        path: &std::path::Path,
        content: Option<&str>,
    ) -> Option<crate::app_state::AppAction> {
        let meta = diag.official_meta.as_ref().expect("hidden rules filtered");
        let mut action = Self::location(ui, diag, path);
        ui.label(egui::RichText::new(
            crate::linter_bridge::MarkdownLinterBridgeOps::diagnostic_message(diag),
        ));

        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 0.0),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                if !meta.docs_url.is_empty() {
                    let docs_text = &crate::i18n::I18nOps::get().linter.docs;
                    if ui.link(docs_text).clicked() {
                        action = Some(crate::app_state::AppAction::OpenLinterDoc(
                            meta.code.to_string(),
                            meta.docs_url.to_string(),
                        ));
                    }
                }

                if let Some(fix) = Self::fix(ui, diag, path, content) {
                    action = Some(fix);
                }
            },
        );

        ui.end_row();

        action
    }
    fn location(
        ui: &mut egui::Ui,
        diag: &MarkdownDiagnostic,
        path: &std::path::Path,
    ) -> Option<AppAction> {
        let mut action = None;
        let button_text = Self::rule_label(diag);
        crate::widgets::AlignCenter::new()
            .shrink_to_fit(true)
            .content(|ui| {
                Self::severity(ui, diag);
                if egui::Widget::ui(
                    egui::Button::selectable(false, button_text).frame_when_inactive(true),
                    ui,
                )
                .clicked()
                {
                    action = Some(crate::app_state::AppAction::SelectDocumentAndJump {
                        path: path.to_path_buf(),
                        line: diag.range.start_line,
                        byte_range: 0..0,
                    });
                }
            })
            .show(ui);
        action
    }
    fn rule_label(diag: &MarkdownDiagnostic) -> egui::RichText {
        let meta = diag.official_meta.as_ref().expect("hidden rules filtered");
        let is_experimental =
            meta.parity == katana_markdown_linter::rules::markdown::RuleParityStatus::Experimental;

        let rule_label = if is_experimental {
            format!("{} (Exp)", meta.code)
        } else {
            meta.code.to_string()
        };

        let location = format!("[{}:{}]", diag.range.start_line, diag.range.start_column);
        let msg = format!("{} {}", location, rule_label);

        let mut button_text = egui::RichText::new(msg);
        if is_experimental {
            button_text = button_text.weak();
        }
        button_text
    }
    fn severity(ui: &mut egui::Ui, diag: &MarkdownDiagnostic) {
        let tc = ui.data(|d| {
            d.get_temp::<katana_platform::theme::ThemeColors>(egui::Id::new("katana_theme_colors"))
        });
        let sev_icon = crate::Icon::CircleFilled;
        let sev_tint = tc.as_ref().map(|colors| {
            let color = match diag.severity {
                DiagnosticSeverity::Error => colors.system.error_text,
                DiagnosticSeverity::Warning => colors.system.warning_text,
                DiagnosticSeverity::Info => colors.system.success_text,
            };
            crate::theme_bridge::ThemeBridgeOps::rgb_to_color32(color)
        });
        let img = sev_icon.image(crate::icon::IconSize::Small);
        let img = if let Some(tint) = sev_tint {
            img.tint(tint)
        } else {
            img
        };
        ui.add(img);
    }
    fn fix(
        ui: &mut egui::Ui,
        diag: &MarkdownDiagnostic,
        path: &std::path::Path,
        content: Option<&str>,
    ) -> Option<AppAction> {
        if crate::linter_bridge::MarkdownLinterBridgeOps::has_applicable_fix_for_content(
            diag, content,
        ) && let Some(fix_info) = &diag.fix_info
        {
            let resp = ui
                .button(&crate::i18n::I18nOps::get().linter.fix)
                .on_hover_ui(|ui| {
                    super::super::fix_preview_renderer::FixPreviewRendererOps::show(
                        ui, fix_info, content,
                    );
                });

            if resp.clicked() {
                return Some(crate::app_state::AppAction::ApplyLintFixesForFiles(vec![
                    crate::app_action::LintFixBatch {
                        path: path.to_path_buf(),
                        fixes: vec![fix_info.clone()],
                        source: content.map(str::to_string),
                    },
                ]));
            }
        }
        None
    }
}
