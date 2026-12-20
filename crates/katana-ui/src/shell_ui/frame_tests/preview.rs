use super::*;
pub(super) fn flatten_shapes<'a>(
    shapes: impl IntoIterator<Item = &'a egui::epaint::ClippedShape>,
) -> Vec<&'a egui::epaint::Shape> {
    fn visit<'a>(shape: &'a egui::epaint::Shape, acc: &mut Vec<&'a egui::epaint::Shape>) {
        match shape {
            egui::epaint::Shape::Vec(children) => {
                for child in children {
                    visit(child, acc);
                }
            }
            _ => acc.push(shape),
        }
    }

    let mut flat = Vec::new();
    for clipped in shapes {
        visit(&clipped.shape, &mut flat);
    }
    flat
}

pub(super) fn state_with_active_doc(path: &std::path::Path) -> AppState {
    let mut state = AppState::new(
        Default::default(),
        Default::default(),
        Default::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state
        .document
        .open_documents
        .push(Document::new(path, "# Heading\n\nBody"));
    state.document.active_doc_idx = Some(0);
    state
}

pub(super) fn app_with_preview_doc(path: &Path, markdown: &str) -> KatanaApp {
    let mut app = KatanaApp::new(state_with_active_doc(path));
    if let Some(doc) = app.state.active_document_mut() {
        doc.buffer = markdown.to_string();
    }
    let mut pane = PreviewPane::default();
    let cache = app.state.config.cache.clone();
    let concurrency = app
        .state
        .config
        .settings
        .settings()
        .performance
        .resolved_diagram_concurrency();
    pane.full_render(markdown, path, cache, false, concurrency);
    pane.wait_for_renders();
    app.tab_previews.push(crate::shell::TabPreviewCache {
        path: path.to_path_buf(),
        pane,
        hash: 0,
    });
    app
}

pub(super) fn app_with_long_preview_doc(path: &Path) -> KatanaApp {
    let long_content = (0..100).map(|i| format!("Line {i}\n")).collect::<String>();
    app_with_preview_doc(path, &long_content)
}
