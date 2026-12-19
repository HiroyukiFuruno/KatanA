use super::*;

fn open_local_html(
    directory: &std::path::Path,
    path: &std::path::Path,
) -> TestResult<(KatanaApp, egui::Context)> {
    let url = url::Url::from_file_path(path).map_err(|_| "file URL")?;
    let ctx = egui::Context::default();
    let mut app = app();
    app.state.workspace.data = Some(katana_core::workspace::Workspace::new(
        directory,
        Vec::new(),
    ));
    app.handle_open_url(&ctx, url.to_string());
    wait_for_browser_frame(&mut app, &ctx)?;
    Ok((app, ctx))
}
#[test]
fn local_html_manual_reload_reads_changed_file_and_updates_frame() -> TestResult {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("reload.html");
    std::fs::write(
        &path,
        "<html><body style=\"background:#ff0000\"><p>Before</p></body></html>",
    )?;
    let (mut app, ctx) = open_local_html(directory.path(), &path)?;
    let previous_session_generation = active_preview_session_generation(&app)?;
    assert!(
        app.html_browser_frame_matching_rgb_pixels_for_test([255, 0, 0])
            .is_some_and(|pixels| pixels > 0)
    );
    assert_changed_file(&mut app, &ctx, &path, previous_session_generation)
}
fn assert_changed_file(
    app: &mut KatanaApp,
    ctx: &egui::Context,
    path: &std::path::Path,
    previous_session_generation: u64,
) -> TestResult {
    std::fs::write(
        path,
        "<html><body style=\"background:#00ff00\"><p>After</p></body></html>",
    )?;
    app.process_action(ctx, AppAction::RefreshDocument { is_manual: true });
    let generation = wait_for_preview_reload(app, ctx, previous_session_generation, [0, 255, 0])?;

    assert_ne!(generation, previous_session_generation);
    assert!(
        app.html_browser_frame_matching_rgb_pixels_for_test([0, 255, 0])
            .is_some_and(|pixels| pixels > 0)
    );
    assert_eq!(
        app.state.document.open_documents[0].buffer,
        "<html><body style=\"background:#00ff00\"><p>After</p></body></html>"
    );
    Ok(())
}

#[test]
fn local_html_manual_reload_forces_new_generation_for_unchanged_content() -> TestResult {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("same.html");
    let content = "<html><body style=\"background:#ff0000\"><p>Same</p></body></html>";
    std::fs::write(&path, content)?;
    let (mut app, ctx) = open_local_html(directory.path(), &path)?;
    let previous_session_generation = active_preview_session_generation(&app)?;

    app.process_action(&ctx, AppAction::RefreshDocument { is_manual: true });
    let generation =
        wait_for_preview_reload(&mut app, &ctx, previous_session_generation, [255, 0, 0])?;

    assert_ne!(generation, previous_session_generation);
    assert_eq!(app.state.document.open_documents[0].buffer, content);
    Ok(())
}

#[test]
fn local_html_manual_reload_preserves_dirty_buffer_when_disk_changes() -> TestResult {
    let _runtime_guard = crate::preview_pane::html_browser_runtime_test_guard();
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("dirty.html");
    let initial = "<html><body style=\"background:#ff0000\"><p>Initial</p></body></html>";
    let unsaved = "<html><body style=\"background:#0000ff\"><p>Unsaved</p></body></html>";
    let disk = "<html><body style=\"background:#00ff00\"><p>Disk</p></body></html>";
    std::fs::write(&path, initial)?;
    let (mut app, ctx) = open_local_html(directory.path(), &path)?;
    app.handle_update_buffer(unsaved.to_string());
    let previous_session_generation = active_preview_session_generation(&app)?;
    std::fs::write(&path, disk)?;

    app.process_action(&ctx, AppAction::RefreshDocument { is_manual: true });
    let generation =
        wait_for_preview_reload(&mut app, &ctx, previous_session_generation, [0, 0, 255])?;

    assert_ne!(generation, previous_session_generation);
    assert!(app.state.document.open_documents[0].is_dirty);
    assert_eq!(app.state.document.open_documents[0].buffer, unsaved);
    assert!(
        app.html_browser_frame_matching_rgb_pixels_for_test([0, 0, 255])
            .is_some_and(|pixels| pixels > 0)
    );
    Ok(())
}
