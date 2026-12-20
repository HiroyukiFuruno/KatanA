use super::*;
#[test]
fn split_preview_wraps_long_lines_without_horizontal_overflow() {
    let ctx = test_context();
    let path = PathBuf::from("/tmp/long-line.md");
    let long_line = "\u{3042}".repeat(240);
    let mut app = app_with_preview_doc(&path, &long_line);
    let (output, preview_rect) =
        render_horizontal_preview(&ctx, &mut app, &path, egui::vec2(900.0, 700.0));
    let shapes = flatten_shapes(output.shapes.iter());
    let text_shape = shapes
        .iter()
        .find_map(|shape| match shape {
            egui::epaint::Shape::Text(text) if text.galley.job.text.contains(&long_line[..60]) => {
                Some(text)
            }
            _ => None,
        })
        .expect("long preview text shape");

    assert!(
        text_shape.galley.rows.len() > 1,
        "long preview line must wrap instead of staying on a single row"
    );
    assert!(
        text_shape.visual_bounding_rect().right()
            <= preview_rect.right() - PREVIEW_CONTENT_PADDING + 4.0,
        "wrapped preview text must stay within the preview panel"
    );
}

#[test]
fn inline_code_uses_configured_background_in_preview() {
    let ctx = test_context();
    let code_background = crate::theme_bridge::WHITE;
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        ctx.style_mut_of(theme, |style| {
            style.visuals.code.bg_color = code_background;
            style.visuals.faint_bg_color = crate::theme_bridge::BLACK;
        });
    }
    let path = PathBuf::from("/tmp/inline-code-background.md");
    let mut app = app_with_preview_doc(&path, "normal `code-background-marker` text");
    let (output, _) = render_horizontal_preview(&ctx, &mut app, &path, egui::vec2(900., 700.));
    let shapes = flatten_shapes(output.shapes.iter());
    let code = shapes.iter().find_map(|shape| match shape {
        egui::epaint::Shape::Text(text) => text.galley.job.sections.iter().find(|section| {
            text.galley.job.text[section.byte_range.start.0..section.byte_range.end.0]
                .contains("code-background-marker")
        }),
        _ => None,
    });
    assert_eq!(
        code.expect("inline code text").format.background,
        code_background
    );
}

#[test]
fn split_preview_wraps_long_inline_code_without_horizontal_overflow() {
    let ctx = test_context();
    let path = PathBuf::from("/tmp/long-inline-code.md");
    let inline_code = format!("`{}`", "\u{3042}".repeat(240));
    let mut app = app_with_preview_doc(&path, &inline_code);
    let (output, preview_rect) =
        render_horizontal_preview(&ctx, &mut app, &path, egui::vec2(900.0, 700.0));
    let shapes = flatten_shapes(output.shapes.iter());
    let text_shape = shapes
        .iter()
        .find_map(|shape| match shape {
            egui::epaint::Shape::Text(text)
                if text.galley.job.text.contains(&"\u{3042}".repeat(60)) =>
            {
                Some(text)
            }
            _ => None,
        })
        .expect("long inline code text shape");

    assert!(
        text_shape.galley.rows.len() > 1,
        "long inline code must wrap instead of staying on a single row"
    );
    assert!(
        text_shape.visual_bounding_rect().right()
            <= preview_rect.right() - PREVIEW_CONTENT_PADDING + 4.0,
        "wrapped inline code must stay within the preview panel"
    );
}

#[test]
fn split_preview_wraps_long_markdown_with_mixed_inline_styles() {
    let ctx = test_context();
    let path = PathBuf::from("/tmp/blockquote-strong.md");
    let markdown = concat!(
        "> **Note:** On macOS Sequoia (15.x), Gatekeeper requires this command for apps not notarized with Apple. ",
        "Alternatively, go to System Settings -> Privacy & Security -> \"Open Anyway\" after the first launch attempt.\n"
    );
    let mut app = app_with_preview_doc(&path, markdown);
    let (output, preview_rect) =
        render_horizontal_preview(&ctx, &mut app, &path, egui::vec2(900.0, 700.0));
    let shapes = flatten_shapes(output.shapes.iter());
    let text_shapes: Vec<&egui::epaint::TextShape> = shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::epaint::Shape::Text(text)
                if text.galley.job.text.contains("Note:")
                    || text.galley.job.text.contains("Gatekeeper requires") =>
            {
                Some(text)
            }
            _ => None,
        })
        .collect();

    assert_mixed_wrap(&text_shapes, preview_rect);
}
fn assert_mixed_wrap(text_shapes: &[&egui::epaint::TextShape], preview_rect: Rect) {
    assert!(
        !text_shapes.is_empty(),
        "expected mixed-style blockquote text shapes"
    );

    let max_right = text_shapes
        .iter()
        .map(|text| text.visual_bounding_rect().right())
        .fold(f32::NEG_INFINITY, f32::max);
    let max_rows = text_shapes
        .iter()
        .map(|text| text.galley.rows.len())
        .max()
        .unwrap_or(0);

    assert!(
        max_rows > 1,
        "mixed-style blockquote must wrap to multiple rows"
    );
    assert!(
        max_right <= preview_rect.right() - PREVIEW_CONTENT_PADDING + 4.0,
        "mixed-style blockquote must stay within preview width, got right edge {max_right}"
    );
}
