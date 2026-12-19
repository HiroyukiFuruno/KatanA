use super::*;
#[derive(Debug, Clone, PartialEq, Eq)]
struct PixelBounds {
    min_x: usize,
    max_x: usize,
    min_y: usize,
    max_y: usize,
}

fn nontransparent_pixel_bounds(
    svg_data: &katana_core::markdown::svg_rasterize::RasterizedSvg,
) -> Option<PixelBounds> {
    let width = svg_data.width as usize;
    let mut bounds: Option<PixelBounds> = None;
    for (index, pixel) in svg_data.rgba.chunks_exact(4).enumerate() {
        if pixel[3] == 0 {
            continue;
        }
        let x = index % width;
        let y = index / width;
        bounds = Some(match bounds {
            Some(mut current) => {
                current.min_x = current.min_x.min(x);
                current.max_x = current.max_x.max(x);
                current.min_y = current.min_y.min(y);
                current.max_y = current.max_y.max(y);
                current
            }
            None => PixelBounds {
                min_x: x,
                max_x: x,
                min_y: y,
                max_y: y,
            },
        });
    }
    bounds
}

const CLASS_DIAGRAM: &str = concat!(
    "classDiagram\n",
    "    class PreviewPane {\n",
    "        +Vec~RenderedSection~ sections\n",
    "        +full_render(source, path)\n",
    "        +wait_for_renders()\n",
    "        +show_content(ui)\n",
    "    }\n",
    "    class RenderedSection {\n",
    "        <<enumeration>>\n",
    "        Markdown\n",
    "        Image\n",
    "        Error\n",
    "        CommandNotFound\n",
    "        NotInstalled\n",
    "        Pending\n",
    "    }\n",
    "    PreviewPane --> RenderedSection\n",
);
/* WHY: Ignored by default because Mermaid rendering depends on a process-global V8
 * runtime / bundle cache whose parallel-init is not yet idempotent. Concrete symptoms:
 *  - on macOS/Linux under `just check-light` (--test-threads=2): first render attempt
 *    transiently returns `"No such file or directory"` even with RENDER_ENV_LOCK held;
 *  - on windows-latest GitHub Actions: Mermaid V8 initialisation hangs Test and Build
 *    well past the job timeout (>1h observed in PR #300).
 * The bounds invariant remains valuable as a manual regression check — run with
 * `cargo test -- --ignored mermaid_class_diagram` when verifying Mermaid raster output.
 * Root-causing the V8 runtime race belongs in katana-render-runtime, not this PR. */
#[ignore = "Mermaid V8 runtime / cache race causes flaky failures and hangs Windows CI"]
#[test]
fn mermaid_class_diagram_keeps_content_within_raster_bounds() {
    let section = with_render_env_lock(|| {
        RendererLogicOps::render_diagram(&DiagramKind::Mermaid, CLASS_DIAGRAM, 0)
    });
    let RenderedSection::Image { svg_data, .. } = section else {
        panic!("Expected Mermaid image section, got: {section:?}");
    };
    let bounds = nontransparent_pixel_bounds(&svg_data).expect("diagram has visible pixels");
    let width = svg_data.width as usize;
    let height = svg_data.height as usize;

    assert_display_bounds(&svg_data, &bounds);
    assert_raster_bounds(&bounds, width, height);
}
fn assert_display_bounds(
    svg_data: &katana_core::markdown::svg_rasterize::RasterizedSvg,
    bounds: &PixelBounds,
) {
    let width = svg_data.width as usize;
    let height = svg_data.height as usize;
    let max_display_height = svg_data.display_width * 1.75;

    assert!(
        svg_data.display_width < 400.0,
        "diagram display width is unexpectedly large: display={} raster={}x{} bounds={:?}",
        svg_data.display_width,
        width,
        height,
        bounds
    );
    assert!(
        svg_data.display_height < max_display_height,
        "diagram display height is unexpectedly large: display={} max={} raster={}x{} bounds={:?}",
        svg_data.display_height,
        max_display_height,
        width,
        height,
        bounds
    );
}
fn assert_raster_bounds(bounds: &PixelBounds, width: usize, height: usize) {
    assert!(
        bounds.min_x < width / 5,
        "diagram content starts too far right: bounds={bounds:?}, image={width}x{height}",
    );
    assert!(
        bounds.min_y < height / 5,
        "diagram content starts too low: bounds={bounds:?}, image={width}x{height}",
    );
    assert!(
        width - bounds.max_x < width / 5,
        "diagram content ends too far left: bounds={bounds:?}, image={width}x{height}",
    );
    assert!(
        height - bounds.max_y < height / 5,
        "diagram content ends too high: bounds={bounds:?}, image={width}x{height}",
    );
}
