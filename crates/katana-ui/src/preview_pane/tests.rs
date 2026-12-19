#![allow(clippy::unwrap_used, clippy::field_reassign_with_default)]
use super::*;
use katana_core::markdown::{DiagramBlock, DiagramKind, DiagramResult};

fn rasterized_test_image(rgba: Vec<u8>) -> katana_core::markdown::svg_rasterize::RasterizedSvg {
    katana_core::markdown::svg_rasterize::RasterizedSvg::new(1, 1, 1.0, 1.0, rgba)
}

const IMAGE_VIEWPORT: egui::Vec2 = egui::vec2(800.0, 600.0);
fn render_test_rasterized_image(
    ctx: &egui::Context,
    state: &mut ViewerState,
    image: &katana_core::markdown::svg_rasterize::RasterizedSvg,
) {
    crate::test_ui::TestUiOps::run(
        ctx,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                IMAGE_VIEWPORT,
            )),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ImageLogicOps::show_rasterized(
                    ui,
                    image,
                    "Mermaid diagram",
                    0,
                    super::image_raster::RasterizedInteraction::Hidden { state: Some(state) },
                    |_, _, _| {},
                );
            });
        },
    );
}

fn with_missing_renderer_assets<ResultValue>(action: impl FnOnce() -> ResultValue) -> ResultValue {
    with_render_env_lock(|| {
        let dir = tempfile::tempdir().unwrap();
        unsafe { std::env::set_var("MERMAID_JS", dir.path().join("missing-mermaid.min.js")) };
        unsafe { std::env::set_var("DRAWIO_JS", dir.path().join("missing-drawio.min.js")) };
        let result = action();
        unsafe { std::env::remove_var("MERMAID_JS") };
        unsafe { std::env::remove_var("DRAWIO_JS") };
        result
    })
}

fn with_render_env_lock<ResultValue>(action: impl FnOnce() -> ResultValue) -> ResultValue {
    crate::test_render_env::RenderEnvLock::with_lock(action)
}

fn with_cached_mermaid_pane(force_render: bool, action: impl FnOnce(&mut PreviewPane)) {
    with_missing_renderer_assets(|| {
        let tmp = tempfile::TempDir::new().unwrap();
        let mut pane = PreviewPane::default();
        let cache: std::sync::Arc<dyn katana_platform::CacheFacade> = std::sync::Arc::new(
            katana_platform::DefaultCacheService::new(tmp.path().join("cache.json")),
        );
        let document_path = std::path::Path::new("/tmp/test.md");
        let diagram_source = "graph TD; A-->B";
        crate::preview_pane::diagram_cache::DiagramRenderCacheCoordinator::store_svg(
            &cache,
            document_path,
            &DiagramKind::Mermaid,
            diagram_source,
            "<svg width=\"10\" height=\"10\"><rect width=\"10\" height=\"10\"/></svg>",
        );
        pane.full_render(
            &format!("```mermaid\n{diagram_source}\n```"),
            document_path,
            cache,
            force_render,
            1,
        );
        action(&mut pane);
    });
}

macro_rules! assert_variant {
    ($expr:expr, $pat:pat) => {
        let val = &$expr;
        assert!(
            if let $pat = val { true } else { false },
            "expected {}, got {:?}",
            stringify!($pat),
            val
        );
    };
}
mod controller_locales_tests;
mod diagram_cache_tests;
mod diagram_results_tests;
mod dispatch_tests;
mod fullscreen_tests;
mod gestures_tests;
mod headings_tests;
mod lifecycle_tests;
mod markdown_images_tests;
mod mermaid_bounds_tests;
mod polling_tests;
mod refresh_tests;
mod texture_tests;
mod viewer_state_tests;
