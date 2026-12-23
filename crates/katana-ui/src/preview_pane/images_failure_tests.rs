use crate::preview_pane::section_local_images::LocalImageLoadingContext;
use crate::preview_pane::{ImageLogicOps, SectionImageOps, SectionLifecycle, ViewerState};
use eframe::egui;
use std::path::Path;
use std::time::{Duration, Instant};

const WAIT_SECONDS: u64 = 5;
const FIXTURE_PIXEL: image::Rgba<u8> = image::Rgba([255, 0, 0, 255]);
const SECTION_INDEX: usize = 0;
const SECTION_DEPTH: usize = 1;
const SECTION_OFFSET: usize = 0;

fn show_image(
    context: &egui::Context,
    loader: &super::local_image_loader::LocalImageLoader,
    path: &Path,
    mut state: Option<&mut ViewerState>,
) -> Option<egui::Rect> {
    let mut rect = None;
    let mut output = context.run_ui(Default::default(), |ui| {
        rect = ImageLogicOps::show_local_image(
            ui,
            path,
            0,
            loader,
            state.as_deref_mut(),
            None,
            |_, _, _| {},
        );
    });
    output.textures_delta.clear();
    rect
}

fn repaint_notifications(
    context: &egui::Context,
    loader: &super::local_image_loader::LocalImageLoader,
) -> std::sync::mpsc::Receiver<()> {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    context.set_request_repaint_callback(move |info| {
        if info.delay.is_zero() {
            let _ = tx.try_send(());
        }
    });
    loader.set_repaint_context(context);
    rx
}

fn wait_for_failed(
    context: &egui::Context,
    loader: &super::local_image_loader::LocalImageLoader,
    path: &Path,
) {
    let background = super::image_background::ImageBackgroundOps::preview_background(
        context,
        context.global_style().visuals.window_fill(),
    );
    let rx = repaint_notifications(context, loader);
    let deadline = Instant::now() + Duration::from_secs(WAIT_SECONDS);
    while Instant::now() < deadline {
        let mut output = context.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
        loader.poll(context.cumulative_pass_nr());
        if matches!(
            loader.request(path, background),
            super::local_image_loader::LocalImageStatus::Failed(_)
        ) {
            return;
        }
        /* WHY: 監視登録やデコード完了が UI に通知されなければ、描画は進まない。 */
        rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("no repaint after watcher registration or missing image decode");
    }
    panic!("missing image must reach the Failed decode state");
}

#[test]
fn failed_local_image_keeps_rect_without_viewer_state() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("missing.png");
    let loader = super::local_image_loader::LocalImageLoader::default();
    let context = egui::Context::default();
    wait_for_failed(&context, &loader, &path);

    let rect = show_image(&context, &loader, &path, None).expect("failure label rect");
    assert!(rect.is_positive());
}

#[test]
fn failed_local_image_keeps_rect_with_viewer_state() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("missing-viewer.png");
    let loader = super::local_image_loader::LocalImageLoader::default();
    let context = egui::Context::default();
    wait_for_failed(&context, &loader, &path);
    let mut state = ViewerState::default();

    let rect = show_image(&context, &loader, &path, Some(&mut state)).expect("failure label rect");
    assert!(rect.is_positive());
    assert!(state.texture.is_none());
}

#[test]
fn pending_local_image_has_no_rect_before_decode() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("pending.png");
    image::RgbaImage::from_pixel(1, 1, FIXTURE_PIXEL)
        .save(&path)
        .expect("PNG fixture");
    let loader = super::local_image_loader::LocalImageLoader::default();
    let context = egui::Context::default();
    let mut state = ViewerState::default();

    assert!(show_image(&context, &loader, &path, Some(&mut state)).is_none());
}

#[test]
fn failed_section_image_marks_drawn_and_anchor() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("missing-section.png");
    let loader = super::local_image_loader::LocalImageLoader::default();
    let context = egui::Context::default();
    wait_for_failed(&context, &loader, &path);
    let mut lifecycle = vec![SectionLifecycle::default()];
    let mut lifecycle_ref = Some(&mut lifecycle);
    let mut anchors = Vec::new();
    let mut anchors_ref = Some(&mut anchors);
    let mut viewer_states = vec![ViewerState::default()];
    render_failed_section(
        &context,
        &path,
        &loader,
        &mut viewer_states,
        &mut lifecycle_ref,
        &mut anchors_ref,
    );

    assert!(lifecycle[0].is_drawn);
    assert_eq!(anchors.len(), 1);
    assert_eq!(anchors[0].0, 0..1);
    assert!(anchors[0].1.is_positive());
}

fn render_failed_section(
    context: &egui::Context,
    path: &Path,
    loader: &super::local_image_loader::LocalImageLoader,
    viewer_states: &mut Vec<ViewerState>,
    lifecycle_ref: &mut Option<&mut Vec<SectionLifecycle>>,
    anchors_ref: &mut Option<&mut Vec<(std::ops::Range<usize>, egui::Rect)>>,
) {
    let mut output = context.run_ui(Default::default(), |ui| {
        SectionImageOps::handle_local_image_section(
            ui,
            path,
            SECTION_INDEX,
            loader,
            LocalImageLoadingContext::InlineMarkdown,
            SECTION_DEPTH,
            SECTION_OFFSET,
            None,
            Some(&mut *viewer_states),
            None,
            lifecycle_ref,
            anchors_ref,
            None,
            false,
        );
    });
    output.textures_delta.clear();
}
