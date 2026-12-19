use super::*;
#[test]
fn split_preview_left_padding_is_consistent() {
    let ctx = test_context();
    let path = PathBuf::from("/tmp/padding.md");
    let mut app = app_with_preview_doc(&path, "# PaddingHeading\n\nBody");
    let (output, preview_rect) =
        render_horizontal_preview(&ctx, &mut app, &path, egui::vec2(1200.0, 800.0));
    let shapes = flatten_shapes(output.shapes.iter());
    let heading_rect = heading_bounds(&shapes, preview_rect);
    let left_padding = heading_rect.left() - preview_rect.left();
    assert!(
        (left_padding - PREVIEW_CONTENT_PADDING).abs() <= 2.0,
        "preview left padding must be {}px, got {left_padding}",
        PREVIEW_CONTENT_PADDING
    );
}

fn heading_bounds(shapes: &[&egui::epaint::Shape], preview_rect: Rect) -> Rect {
    shapes
        .iter()
        .find_map(|shape| match shape {
            egui::epaint::Shape::Text(text) if text.galley.job.text.contains("PaddingHeading") => {
                let rect = text.visual_bounding_rect();
                if rect.left() >= preview_rect.left() - 1.0 {
                    Some(rect)
                } else {
                    None
                }
            }
            _ => None,
        })
        .expect("heading text shape")
}
fn html_preview(path: &Path) -> KatanaApp {
    std::fs::write(path, "<h1>PaddingHeading</h1>\n<p>Body</p>").unwrap();
    let mut state = AppState::new(
        Default::default(),
        Default::default(),
        Default::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state
        .document
        .open_documents
        .push(katana_core::document::Document::new(
            path,
            "<h1>PaddingHeading</h1>\n<p>Body</p>",
        ));
    state.document.active_doc_idx = Some(0);
    let mut app = KatanaApp::new(state);
    app.refresh_preview(path, "<h1>PaddingHeading</h1>\n<p>Body</p>");
    app
}
#[test]
fn split_preview_html_display_rect_matches_preview_panel() {
    let ctx = test_context();
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("padding.html");
    let mut app = html_preview(&path);
    let (_, preview_rect) =
        render_horizontal_preview(&ctx, &mut app, &path, egui::vec2(1200.0, 800.0));

    let pane = app
        .tab_previews
        .iter()
        .find(|preview| preview.path == path)
        .expect("expected active html tab preview");
    assert!(pane.pane.has_html_browser());

    let browser_rect = app
        .html_browser_display_rect_for_test()
        .expect("html browser display rect");

    assert_rect(browser_rect, preview_rect);
}
fn assert_rect(browser_rect: Rect, preview_rect: Rect) {
    assert!(
        (browser_rect.left() - preview_rect.left()).abs() <= 1.0,
        "html browser left edge should match preview panel left edge, got diff {}",
        (browser_rect.left() - preview_rect.left()).abs()
    );
    assert!(
        (browser_rect.top() - preview_rect.top()).abs() <= 1.0,
        "html browser top edge should match preview panel top edge, got diff {}",
        (browser_rect.top() - preview_rect.top()).abs()
    );
    assert!(
        (browser_rect.width() - preview_rect.width()).abs() <= 1.0,
        "html browser width should match preview panel width, got diff {}",
        (browser_rect.width() - preview_rect.width()).abs()
    );
    assert!(
        (browser_rect.height() - preview_rect.height()).abs() <= 1.0,
        "html browser height should match preview panel height, got diff {}",
        (browser_rect.height() - preview_rect.height()).abs()
    );
}
