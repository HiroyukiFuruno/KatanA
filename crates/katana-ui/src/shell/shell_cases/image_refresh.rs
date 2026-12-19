use super::*;

#[test]
fn automatic_image_refresh_preserves_ready_texture_and_watcher_reload() {
    let _headless_lock = HEADLESS_ENV_LOCK.lock().expect("headless env lock");
    let _headless = HeadlessEnvGuard::new();
    let _render_lock = crate::test_render_env::RenderEnvLock::lock();
    let directory = tempfile::tempdir().expect("PNG copy directory");

    let image_path = original_png(&directory);
    let mut app = make_app();
    let (context, repaint_rx) = repaint_context();
    app.handle_select_document(image_path.clone(), true);
    let ready_texture = wait_for_local_image_texture(&mut app, &context, &image_path, &repaint_rx);
    let ready_snapshot = image_pipeline_snapshot(&app, &image_path);
    assert_automatic_refresh(
        &mut app,
        &context,
        &image_path,
        ready_texture,
        ready_snapshot,
    );
    let revision = manual_refresh(&mut app, &context, &image_path, ready_snapshot.0);
    let manual_texture = wait_for_local_image_texture(&mut app, &context, &image_path, &repaint_rx);
    replace_image(&image_path);
    wait_for_reload(
        &mut app,
        &context,
        &image_path,
        &repaint_rx,
        manual_texture,
        revision,
    );
}

fn original_png(directory: &tempfile::TempDir) -> std::path::PathBuf {
    const SIDE: u32 = 64;
    let image_path = directory.path().join("original.png");
    image::RgbaImage::from_pixel(SIDE, SIDE, FIRST_COLOR)
        .save(&image_path)
        .expect("write disposable PNG fixture");

    image_path
}
fn assert_automatic_refresh(
    app: &mut KatanaApp,
    context: &egui::Context,
    image_path: &std::path::Path,
    ready_texture: egui::TextureId,
    ready_snapshot: (u64, u64, u64, u64),
) {
    app.process_action(
        context,
        crate::app_state::AppAction::RefreshDocument { is_manual: false },
    );
    let automatic_snapshot = image_pipeline_snapshot(app, image_path);
    assert_eq!(
        automatic_snapshot, ready_snapshot,
        "automatic refresh of unchanged image must preserve its preview session and cache"
    );
    assert_eq!(
        paint_loaded_local_image(app, context, image_path),
        Some(ready_texture),
        "automatic refresh must retain the unchanged image texture"
    );
}
fn replace_image(image_path: &std::path::Path) {
    let changed_path = image_path.with_file_name("replacement.png");
    image::RgbaImage::from_pixel(SMALL_SIDE, SMALL_SIDE, SECOND_COLOR)
        .save(&changed_path)
        .expect("write replacement PNG in disposable directory");
    std::fs::rename(&changed_path, image_path).expect("atomically replace disposable PNG");
}
fn wait_for_reload(
    app: &mut KatanaApp,
    context: &egui::Context,
    image_path: &std::path::Path,
    repaint_rx: &mpsc::Receiver<(Instant, Duration)>,
    manual_texture: egui::TextureId,
    revision_before_change: u64,
) {
    let change_deadline = Instant::now() + IMAGE_DEADLINE;
    loop {
        let remaining = change_deadline.saturating_duration_since(Instant::now());
        assert!(
            !remaining.is_zero(),
            "watcher did not reload the changed PNG"
        );
        let (requested_at, delay) = repaint_rx
            .recv_timeout(remaining)
            .expect("wait for watcher repaint callback");
        let scheduled_at = requested_at + delay;
        let wait = scheduled_at.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
        let changed_texture = paint_loaded_local_image(app, context, image_path);
        let changed_snapshot = image_pipeline_snapshot(app, image_path);
        if changed_snapshot.3 > revision_before_change
            && changed_texture.is_some_and(|texture| texture != manual_texture)
        {
            break;
        }
    }
}

fn watched_image(
    path: &std::path::Path,
) -> (
    KatanaApp,
    egui::Context,
    mpsc::Receiver<(Instant, Duration)>,
    egui::TextureId,
) {
    let mut app = make_app();
    let (context, rx) = repaint_context();
    app.handle_select_document(path.to_path_buf(), true);
    let texture = wait_for_local_image_texture(&mut app, &context, path, &rx);
    (app, context, rx, texture)
}
#[test]
fn registering_another_image_watcher_does_not_clear_ready_texture() {
    let _headless_lock = HEADLESS_ENV_LOCK.lock().expect("headless env lock");
    let _headless = HeadlessEnvGuard::new();
    let _render_lock = crate::test_render_env::RenderEnvLock::lock();

    let first_directory = tempfile::tempdir().expect("first PNG copy directory");
    let first_path = first_directory.path().join("first.png");
    image::RgbaImage::from_pixel(64, 64, FIRST_COLOR)
        .save(&first_path)
        .expect("write first disposable PNG fixture");
    let second_directory = tempfile::tempdir().expect("second PNG copy directory");
    let second_path = second_directory.path().join("second.png");
    image::RgbaImage::from_pixel(64, 64, SECOND_COLOR)
        .save(&second_path)
        .expect("write second disposable PNG fixture");

    let (mut first_app, first_context, _first_rx, first_texture) = watched_image(&first_path);
    let _second = watched_image(&second_path);
    first_app.process_action(
        &first_context,
        crate::app_state::AppAction::RefreshDocument { is_manual: false },
    );
    assert_eq!(
        paint_loaded_local_image(&mut first_app, &first_context, &first_path),
        Some(first_texture),
        "a different watch registration must not invalidate this ready image"
    );
}

pub(super) fn verify_both_loaders() {
    let directory = tempfile::tempdir().expect("PNG cache directory");
    let first = directory.path().join("active.png");
    let second = directory.path().join("inactive.png");
    image::RgbaImage::from_pixel(SMALL_SIDE, SMALL_SIDE, FIRST_COLOR)
        .save(&first)
        .expect("write active PNG");
    image::RgbaImage::from_pixel(SMALL_SIDE, SMALL_SIDE, SECOND_COLOR)
        .save(&second)
        .expect("write inactive PNG");

    let mut app = make_app();
    let (context, repaint_rx) = repaint_context();
    app.handle_select_document(first.clone(), true);
    app.handle_select_document(second.clone(), true);
    let _ = wait_for_local_image_texture(&mut app, &context, &first, &repaint_rx);
    let _ = wait_for_local_image_texture(&mut app, &context, &second, &repaint_rx);
    app.tab_previews[0].pane.fullscreen_image = Some(0);

    app.process_action(&context, crate::app_state::AppAction::ClearAllCaches);

    assert_eq!(app.tab_previews[0].pane.fullscreen_image, Some(0));
    assert_eq!(paint_loaded_local_image(&mut app, &context, &first), None);
    assert_eq!(paint_loaded_local_image(&mut app, &context, &second), None);
    let _ = wait_for_local_image_texture(&mut app, &context, &first, &repaint_rx);
    let _ = wait_for_local_image_texture(&mut app, &context, &second, &repaint_rx);
}

fn manual_refresh(
    app: &mut KatanaApp,
    context: &egui::Context,
    path: &std::path::Path,
    previous_session: u64,
) -> u64 {
    app.process_action(
        context,
        crate::app_state::AppAction::RefreshDocument { is_manual: true },
    );
    let manual_snapshot = image_pipeline_snapshot(app, path);
    assert_ne!(
        manual_snapshot.0, previous_session,
        "manual refresh must still create a fresh preview session"
    );
    manual_snapshot.3
}
const SMALL_SIDE: u32 = 8;
const FIRST_COLOR: image::Rgba<u8> = image::Rgba([181, 46, 93, 255]);
const SECOND_COLOR: image::Rgba<u8> = image::Rgba([23, 145, 219, 255]);
