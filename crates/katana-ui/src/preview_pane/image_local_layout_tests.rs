use super::ImageLogicOps;
use crate::preview_pane::{ViewerState, local_image_loader::LocalImageLoader};
use eframe::egui;
use egui_kittest::Harness;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[path = "image_local_layout_helpers.rs"]
mod image_local_layout_helpers;
use image_local_layout_helpers::assert_actual_control_bounds;

const OPAQUE_RED: image::Rgba<u8> = image::Rgba([u8::MAX, 0, 0, u8::MAX]);
const READY_TEXTURE_TIMEOUT_SECS: u64 = 5;
const IMAGE_INDEX: usize = 0;
const FRAME_START: u64 = 0;
const FRAME_STEP: u64 = 1;
const LAYOUT_TOLERANCE: f32 = 0.01;
const CONTROL_OFFSET: f32 = 8.0;
const CONTROL_TOLERANCE: f32 = 1.0;
const MAX_SCALE: f32 = 1.0;
const ZERO_AREA: f32 = 0.0;
const CONTROL_COUNT: usize = 8;

#[derive(Clone, Copy)]
struct LayoutBounds {
    image: egui::Rect,
    selection: egui::Rect,
    following: egui::Rect,
    cursor_y: f32,
    texture: egui::TextureId,
}

#[test]
fn local_png_wide_image_controls_follow_image_and_selection() {
    assert_local_png_layout([640, 24], egui::vec2(800.0, 480.0));
}

#[test]
fn local_png_small_image_controls_follow_image_and_selection() {
    assert_local_png_layout([16, 12], egui::vec2(800.0, 480.0));
}

#[test]
fn local_png_controls_follow_image_in_narrow_viewport() {
    assert_local_png_layout([640, 24], egui::vec2(160.0, 480.0));
}

#[test]
fn local_png_taller_than_device_limit_remains_displayable_with_controls() {
    assert_local_png_layout([16, 19067], egui::vec2(800.0, 480.0));
}

#[test]
fn local_png_wider_than_device_limit_remains_displayable_with_controls() {
    assert_local_png_layout([19067, 16], egui::vec2(800.0, 480.0));
}

fn assert_local_png_layout(size: [u32; 2], viewport: egui::Vec2) {
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    let (mut harness, recorded) = build_local_png_harness(size, viewport);
    let deadline = Instant::now() + Duration::from_secs(READY_TEXTURE_TIMEOUT_SECS);
    /* WHY: 実ファイルの非同期デコードと通知をフレームで回収し、固定待機やデコードの代替を使わない。 */
    while recorded.lock().expect("PNG layout lock").is_none() && Instant::now() < deadline {
        harness.step();
        std::thread::yield_now();
    }
    let bounds = recorded
        .lock()
        .expect("PNG layout lock")
        .expect("real PNG texture must become ready within the GUI test budget");
    let painted = painted_bounds(&harness, bounds.texture);
    assert_layout_dimensions(size, bounds, painted);
    assert_layout_position(bounds);
    assert_actual_control_bounds(&harness, bounds);
}

fn build_local_png_harness(
    size: [u32; 2],
    viewport: egui::Vec2,
) -> (Harness<'static>, Arc<Mutex<Option<LayoutBounds>>>) {
    let directory = tempfile::tempdir().expect("PNG fixture directory");
    let path = directory.path().join("layout.png");
    image::RgbaImage::from_pixel(size[0], size[1], OPAQUE_RED)
        .save(&path)
        .expect("write PNG fixture");
    let recorded = Arc::new(Mutex::new(None));
    let loader = LocalImageLoader::default();
    let harness = build_local_png_ui(directory, path, viewport, recorded.clone(), loader);
    (harness, recorded)
}

fn build_local_png_ui(
    directory: tempfile::TempDir,
    path: std::path::PathBuf,
    viewport: egui::Vec2,
    recorded: Arc<Mutex<Option<LayoutBounds>>>,
    loader: LocalImageLoader,
) -> Harness<'static> {
    let observed = Arc::clone(&recorded);
    let mut state = ViewerState::default();
    let mut frame = FRAME_START;
    Harness::builder().with_size(viewport).build_ui(move |ui| {
        let _directory = &directory;
        loader.poll(frame);
        frame += FRAME_STEP;
        let mut image_bounds = None;
        let selection = ImageLogicOps::show_local_image(
            ui,
            &path,
            IMAGE_INDEX,
            &loader,
            Some(&mut state),
            None,
            |_, rect, _| image_bounds = Some(rect),
        );
        record_local_bounds(&observed, ui, image_bounds, selection, &state);
    })
}

fn record_local_bounds(
    observed: &Arc<Mutex<Option<LayoutBounds>>>,
    ui: &mut egui::Ui,
    image_bounds: Option<egui::Rect>,
    selection: Option<egui::Rect>,
    state: &ViewerState,
) {
    if let (Some(image), Some(selection), Some(texture)) =
        (image_bounds, selection, state.texture.as_ref())
    {
        let cursor_y = ui.cursor().top();
        let following = ui.separator().rect;
        *observed.lock().expect("PNG layout lock") = Some(LayoutBounds {
            image,
            selection,
            following,
            cursor_y,
            texture: texture.id(),
        });
    }
}

fn painted_bounds(harness: &Harness<'_>, texture: egui::TextureId) -> egui::Rect {
    harness
        .output()
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id == texture => Some(mesh.calc_bounds()),
            _ => None,
        })
        .expect("ready PNG texture must be painted by the real caller")
}

fn assert_layout_dimensions(size: [u32; 2], bounds: LayoutBounds, painted: egui::Rect) {
    let scale = (bounds.image.width() / size[0] as f32).min(MAX_SCALE);
    assert!((painted.width() - size[0] as f32 * scale).abs() < LAYOUT_TOLERANCE);
    assert!((painted.height() - size[1] as f32 * scale).abs() < LAYOUT_TOLERANCE);
    assert!((painted.center().x - bounds.image.center().x).abs() < LAYOUT_TOLERANCE);
    assert!(bounds.image.contains_rect(painted));
}

fn assert_layout_position(bounds: LayoutBounds) {
    assert!(
        bounds.cursor_y >= bounds.selection.bottom(),
        "cursor y={}, selection {:?}",
        bounds.cursor_y,
        bounds.selection
    );
    assert!(
        bounds.following.top() >= bounds.selection.bottom(),
        "following {:?}, selection {:?}",
        bounds.following,
        bounds.selection
    );
}
