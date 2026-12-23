use super::browser_assertions::async_assert_deadline;
use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn validate_open_file_waits(step: &crate::request::OpenFileStep) -> Result<()> {
    ensure!(
        [
            step.wait_for_html_frame,
            step.wait_for_document_frame,
            step.wait_for_local_image_texture
        ]
        .into_iter()
        .filter(|enabled| *enabled)
        .count()
            <= 1,
        "open_file cannot wait for multiple frame types"
    );
    Ok(())
}

pub(super) fn local_image_frame_size(
    ctx: &egui::Context,
    shapes: &[egui::epaint::ClippedShape],
) -> Result<Option<[usize; 2]>> {
    let manager = ctx.tex_manager();
    let manager = manager.read();
    for clipped in shapes {
        if !clipped.clip_rect.is_positive() {
            continue;
        }
        let texture_id = match &clipped.shape {
            egui::Shape::Mesh(mesh)
                if !mesh.indices.is_empty() && clipped.clip_rect.intersects(mesh.calc_bounds()) =>
            {
                Some(mesh.texture_id)
            }
            egui::Shape::Rect(rect)
                if rect.rect.is_positive() && clipped.clip_rect.intersects(rect.rect) =>
            {
                rect.brush.as_ref().map(|brush| brush.fill_texture_id)
            }
            _ => None,
        };
        if let Some(texture_id) = texture_id {
            if let Some(meta) = manager.meta(texture_id) {
                if meta.name.starts_with("local_image_") {
                    let limit = ctx.input(|input| input.max_texture_side);
                    ensure!(
                        meta.resolution
                            .iter()
                            .all(|side| *side > 0 && *side <= limit),
                        "local image texture {:?} exceeds device limit {limit}",
                        meta.resolution
                    );
                    return Ok(Some(meta.resolution));
                }
            }
        }
    }
    Ok(None)
}

pub(super) fn wait_for_local_image_frame(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    path: &Path,
    timeout_seconds: f64,
) -> Result<()> {
    ensure!(
        timeout_seconds <= DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS,
        "local image timeout exceeds 30 seconds"
    );
    let deadline = async_assert_deadline(timeout_seconds)?;
    let started = Instant::now();
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        if harness
            .state_mut()
            .app_state_for_test()
            .active_path()
            .as_deref()
            == Some(path)
        {
            if let Some(size) = local_image_frame_size(&harness.ctx, &harness.output().shapes)? {
                println!(
                    "  local image frame ready in {:.3}s: {}x{}",
                    started.elapsed().as_secs_f64(),
                    size[0],
                    size[1]
                );
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            bail!("local image did not appear within {timeout_seconds:.2}s");
        }
        sleep_frame(60.0);
    }
}
