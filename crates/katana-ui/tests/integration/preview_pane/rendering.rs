use katana_document_viewer::{DocumentKind, MarkdownSource, PreviewConfig, PreviewRenderEngine};
use katana_platform::InMemoryCacheService;
use katana_ui::preview_pane::{PreviewPane, RenderedSection};
use std::sync::Arc;

fn markdown_texts(sections: &[RenderedSection]) -> Vec<&str> {
    sections
        .iter()
        .filter_map(|s| match s {
            RenderedSection::Markdown(md, _) => Some(md.as_str()),
            _ => None,
        })
        .collect()
}

#[path = "buffer_refresh.rs"]
mod buffer_refresh;

#[path = "diagram_sections.rs"]
mod diagram_sections;

#[path = "html_document_route.rs"]
mod html_document_route;
