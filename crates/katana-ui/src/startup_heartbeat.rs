use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use std::{io::Write, path::Path};

static HEARTBEAT_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) struct StartupHeartbeat;

pub(crate) struct StartupFrameDiagnostics {
    started_at: Instant,
    cumulative_pass_nr: u64,
    prepared_at: Option<Instant>,
    panels_at: Option<Instant>,
}

impl StartupHeartbeat {
    pub(crate) fn is_enabled() -> bool {
        std::env::var_os("KATANA_STARTUP_HEARTBEAT").is_some()
    }

    pub(crate) fn begin_frame(
        ctx: &eframe::egui::Context,
        frame: &eframe::Frame,
    ) -> Option<StartupFrameDiagnostics> {
        if !Self::is_enabled() || !crate::debug_log::DebugLog::is_enabled() {
            return None;
        }

        let (started_at, cumulative_pass_nr) = Self::trace_frame_begin(ctx, frame);
        Some(StartupFrameDiagnostics {
            started_at,
            cumulative_pass_nr,
            prepared_at: None,
            panels_at: None,
        })
    }

    fn trace_frame_begin(ctx: &eframe::egui::Context, frame: &eframe::Frame) -> (Instant, u64) {
        let viewport = ctx.viewport_rect();
        let content = ctx.content_rect();
        let (viewport_minimized, viewport_occluded, viewport_focused) = ctx.input(|input| {
            let viewport = input.viewport();
            (viewport.minimized, viewport.occluded, input.focused)
        });
        let started_at = Instant::now();
        let cumulative_pass_nr = ctx.cumulative_pass_nr();
        tracing::info!(
            event = "startup_heartbeat_frame_begin",
            cumulative_pass_nr,
            previous_cpu_usage = ?frame.info().cpu_usage,
            viewport_id = ?ctx.viewport_id(),
            viewport_width_points = viewport.width(),
            viewport_height_points = viewport.height(),
            content_width_points = content.width(),
            content_height_points = content.height(),
            pixels_per_point = ctx.pixels_per_point(),
            viewport_minimized = ?viewport_minimized,
            viewport_occluded = ?viewport_occluded,
            viewport_focused = ?viewport_focused,
            heartbeat_frame = HEARTBEAT_FRAME.load(Ordering::Relaxed) + 1,
            repaint_causes = ?ctx.repaint_causes(),
            "startup heartbeat frame begin"
        );

        (started_at, cumulative_pass_nr)
    }
    pub(crate) fn mark_prepared(diagnostics: &mut Option<StartupFrameDiagnostics>) {
        if let Some(diagnostics) = diagnostics {
            diagnostics.prepared_at = Some(Instant::now());
        }
    }

    pub(crate) fn mark_panels(diagnostics: &mut Option<StartupFrameDiagnostics>) {
        if let Some(diagnostics) = diagnostics {
            diagnostics.panels_at = Some(Instant::now());
        }
    }

    pub(crate) fn record_completed_frame_with_diagnostics(
        diagnostics: Option<StartupFrameDiagnostics>,
    ) {
        let Some(diagnostics) = diagnostics else {
            Self::record_completed_frame();
            return;
        };

        let heartbeat_started_at = Instant::now();
        Self::record_completed_frame();
        let heartbeat_finished_at = Instant::now();
        Self::trace_frame_end(diagnostics, heartbeat_started_at, heartbeat_finished_at);
    }

    fn trace_frame_end(
        diagnostics: StartupFrameDiagnostics,
        heartbeat_started_at: Instant,
        heartbeat_finished_at: Instant,
    ) {
        let elapsed = |at: Instant| at.duration_since(diagnostics.started_at).as_micros() as u64;
        let ui_elapsed_us = elapsed(heartbeat_started_at);
        let prepared_elapsed_us = diagnostics.prepared_at.map(elapsed);
        let panels_elapsed_us = diagnostics.panels_at.map(elapsed);
        let heartbeat_record_us = heartbeat_finished_at
            .duration_since(heartbeat_started_at)
            .as_micros() as u64;
        let frame_elapsed_us = elapsed(heartbeat_finished_at);
        let heartbeat_frame = HEARTBEAT_FRAME.load(Ordering::Relaxed);
        tracing::info!(
            event = "startup_heartbeat_frame_end",
            cumulative_pass_nr = diagnostics.cumulative_pass_nr,
            ui_elapsed_us,
            frame_elapsed_us,
            prepared_elapsed_us,
            panels_elapsed_us,
            heartbeat_record_called = true,
            heartbeat_record_us,
            heartbeat_frame,
            "startup heartbeat frame end"
        );
    }

    pub(crate) fn record_completed_frame() {
        let Ok(path) = std::env::var("KATANA_STARTUP_HEARTBEAT") else {
            return;
        };
        let frame = HEARTBEAT_FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        if let Err(error) = write_frame(Path::new(&path), frame) {
            tracing::error!(path, %error, "failed to write startup heartbeat");
        }
    }

    fn contents(frame: u64) -> String {
        format!("first-frame\nframe={frame}\n")
    }
}

fn write_frame(path: &Path, frame: u64) -> std::io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(StartupHeartbeat::contents(frame).as_bytes())?;
    let mut temporary_path = temporary.into_temp_path();
    /* WHY: Windowsの読取中ハンドルを扱う置換を、標準renameのPOSIX対応経路に任せる。 */
    std::fs::rename(&temporary_path, path)?;
    temporary_path.disable_cleanup(true);
    Ok(())
}

#[cfg(test)]
mod tests;
