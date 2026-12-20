use super::*;
use crate::preview_pane::{ImageLogicOps, ViewerState, ViewerTextureIdentity};
use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

mod watch_retry;

const READY_TEXTURE_TIMEOUT_SECS: u64 = 5;
const IMAGE_WAIT_SECS: u64 = 5;
const OPAQUE: u8 = 255;

fn show_image(
    context: &egui::Context,
    loader: &LocalImageLoader,
    path: &std::path::Path,
    state: &mut ViewerState,
) {
    let mut output = context.run_ui(Default::default(), |ui| {
        let _ =
            ImageLogicOps::show_local_image(ui, path, 0, loader, Some(state), None, |_, _, _| {});
    });
    output.textures_delta.clear();
}

fn show_fullscreen_image(
    context: &egui::Context,
    loader: &LocalImageLoader,
    path: &std::path::Path,
    state: &mut ViewerState,
) {
    let mut output = context.run_ui(Default::default(), |_| {
        crate::preview_pane::fullscreen_local::show_fullscreen_local(
            context, path, "close", state, 0, loader,
        );
    });
    output.textures_delta.clear();
}

fn seed_due_watch_failure(loader: &LocalImageLoader, path: &std::path::Path) {
    loader.store_watch_error(
        path.to_path_buf(),
        "watch unavailable".to_owned(),
        loader.generation(),
    );
    loader.clear_watch_state(path);
    loader
        .inner
        .watch_errors
        .lock()
        .expect("watch errors")
        .get_mut(path)
        .expect("watch failure")
        .deadline = Instant::now();
    loader
        .inner
        .watch_pending
        .lock()
        .expect("watch pending")
        .insert(path.to_path_buf());
}

fn retry_attempts(loader: &LocalImageLoader, path: &std::path::Path) -> u32 {
    loader
        .inner
        .watch_errors
        .lock()
        .expect("watch errors")
        .get(path)
        .expect("watch failure")
        .attempts
}

fn wait_ready_texture(
    loader: &LocalImageLoader,
    context: &egui::Context,
    path: &std::path::Path,
) -> egui::TextureHandle {
    let deadline = Instant::now() + Duration::from_secs(READY_TEXTURE_TIMEOUT_SECS);
    let mut frame = 0;
    while Instant::now() < deadline {
        loader.poll(frame);
        if let LocalTextureStatus::Ready(texture) =
            loader.texture(context, path, crate::theme_bridge::WHITE, 0)
        {
            return texture.handle;
        }
        frame += 1;
        std::thread::yield_now();
    }
    panic!("image texture did not become ready");
}

fn settle_initial_repaints(context: &egui::Context) {
    const MAX_SETTLE_FRAMES: usize = 8;
    /* WHY: 初期texture取得だけでは登録通知などの再描画要求が残るため、idle通知の計測前に実frameで消費する。 */
    for _ in 0..MAX_SETTLE_FRAMES {
        if !context.has_requested_repaint() {
            return;
        }
        let mut output = context.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
    }
    assert!(
        !context.has_requested_repaint(),
        "initial egui repaint did not settle across frames"
    );
}

#[test]
fn initial_repaint_is_consumed_before_idle_wakeup_measurement() {
    let context = egui::Context::default();
    assert!(context.has_requested_repaint());
    settle_initial_repaints(&context);
    assert!(!context.has_requested_repaint());
}

#[test]
fn viewer_state_entry_repaints_and_replaces_texture_after_atomic_write() {
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("fixture directory");
    let path = directory.path().join("image.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]))
        .save(&path)
        .expect("initial PNG");
    let loader = LocalImageLoader::default();
    let context = egui::Context::default();
    let mut state = ViewerState::default();
    let initial = load_initial_viewer_texture(&loader, &context, &path, &mut state);
    let repaint = Arc::new(AtomicBool::new(false));
    let callback_repaint = Arc::clone(&repaint);
    context.set_request_repaint_callback(move |_| {
        callback_repaint.store(true, Ordering::Release);
    });
    repaint.store(false, Ordering::Release);

    replace_and_assert_repaint(
        &directory, &path, &loader, &context, &mut state, initial, repaint,
    );
}

fn load_initial_viewer_texture(
    loader: &LocalImageLoader,
    context: &egui::Context,
    path: &Path,
    state: &mut ViewerState,
) -> (ViewerTextureIdentity, egui::TextureId) {
    let deadline = Instant::now() + Duration::from_secs(IMAGE_WAIT_SECS);
    while state.texture.is_none() && Instant::now() < deadline {
        loader.poll(0);
        show_image(context, loader, path, state);
        std::thread::yield_now();
    }
    let identity = state.texture_identity.expect("initial viewer texture");
    let texture = state.texture.as_ref().expect("initial texture").id();
    settle_initial_repaints(context);
    assert!(!context.has_requested_repaint());
    (identity, texture)
}

fn replace_and_assert_repaint(
    directory: &tempfile::TempDir,
    path: &Path,
    loader: &LocalImageLoader,
    context: &egui::Context,
    state: &mut ViewerState,
    initial: (ViewerTextureIdentity, egui::TextureId),
    repaint: Arc<AtomicBool>,
) {
    replace_fixture(directory, path);
    let deadline = Instant::now() + Duration::from_secs(IMAGE_WAIT_SECS);
    while !repaint.load(Ordering::Acquire) && Instant::now() < deadline {
        std::thread::yield_now();
    }
    assert!(repaint.load(Ordering::Acquire));
    while Instant::now() < deadline {
        loader.poll(0);
        show_image(context, loader, path, state);
        if state.texture_identity != Some(initial.0) && state.texture.is_some() {
            break;
        }
        std::thread::yield_now();
    }
    assert_ne!(state.texture_identity, Some(initial.0));
    assert_ne!(
        state.texture.as_ref().expect("replacement texture").id(),
        initial.1
    );
}

fn replace_fixture(directory: &tempfile::TempDir, path: &Path) {
    let replacement = directory.path().join("replacement.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([0, OPAQUE, 0, OPAQUE]))
        .save(&replacement)
        .expect("replacement PNG");
    std::fs::rename(replacement, path).expect("atomic replacement");
}
