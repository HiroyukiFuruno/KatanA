use egui_kittest::{Harness, kittest::Queryable};
use katana_ui::i18n::I18nOps;
use katana_ui::preview_pane::{PreviewPane, RenderedSection};
use std::path::Path;

const DRAWIO_SOURCE: &str = r#"<mxGraphModel>
  <root>
    <mxCell id="0"/>
    <mxCell id="1" parent="0"/>
    <mxCell id="2" value="Hello" style="rounded=1;" vertex="1" parent="1">
      <mxGeometry x="100" y="100" width="120" height="60" as="geometry"/>
    </mxCell>
  </root>
</mxGraphModel>"#;

fn diagram_md(lang: &str, body: &str) -> String {
    format!("# Diagram Test\n\n```{lang}\n{body}\n```\n\n## Footer\n")
}

fn render_and_wait(lang: &str, source: &str) -> PreviewPane {
    let md = diagram_md(lang, source);
    let mut pane = PreviewPane::default();
    pane.full_render(
        &md,
        Path::new("/tmp/test.md"),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
        false,
        4,
    );
    pane.wait_for_renders();
    pane
}

fn build_harness(sections: Vec<RenderedSection>, width: f32, height: f32) -> Harness<'static> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, height))
        .build_ui(move |ui| {
            let mut pane = PreviewPane::default();
            pane.sections = sections.clone();
            pane.show_content(ui, None, None, None, None);
        });
    for _ in 0..5 {
        harness.step();
    }
    harness.run();
    harness
}

fn assert_standard_diagram_markdown_visible(harness: &Harness) {
    let _heading = harness.get_by_label("Diagram Test");
    let _footer = harness.get_by_label("Footer");
}

fn is_rendered_or_code_fallback(section: &RenderedSection, language: &str) -> bool {
    matches!(
        section,
        RenderedSection::Image { .. }
            | RenderedSection::NotInstalled { .. }
            | RenderedSection::Error { .. }
    ) || matches!(
        section,
        RenderedSection::Markdown(markdown, _)
            if markdown.contains("not supported")
                && markdown.contains(&format!("```{language}"))
    )
}

#[path = "diagram_states.rs"]
mod diagram_states;
