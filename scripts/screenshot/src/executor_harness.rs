use crate::capture::PngBounds;
use crate::http_fixture::FixtureHttpServer;
use crate::memory_observer::MemoryObserver;
use crate::request::{
    AssertActiveDocumentStep, AssertDiffReviewStep, AssertHtmlBrowserFrameContainsRgbStep,
    AssertHtmlBrowserOriginStep, ClickButton, Fixture, ScrollDirection, Step, UiAction,
    VideoFormat,
};
use anyhow::{Context, Result, bail, ensure};
use egui_kittest::{Harness, kittest::Queryable};
use katana_core::markdown::ExporterTrait;
use katana_core::system::ProcessService;
use katana_core::workspace::TreeEntry;
use katana_platform::theme::{ThemeMode, ThemePreset};
use katana_ui::app_state::{AppAction, AppState, SettingsSection, SettingsTab};
use katana_ui::shell::KatanaApp;
use katana_ui::state::command_palette::{CommandPaletteExecutePayload, CommandPaletteResult};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const HARNESS_PIXELS_PER_POINT: f32 = 2.0;
const DOCUMENT_SCREENSHOT_SETTLE_TIMEOUT_SECONDS: f64 = 30.0;

#[cfg(test)]
#[path = "executor_lifecycle_tests.rs"]
mod lifecycle_tests;

#[derive(Debug, Clone, PartialEq, Eq)]
struct HtmlBrowserFrameIdentity {
    document_path: PathBuf,
    origin: String,
    generation: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DocumentFrameIdentity {
    document_path: PathBuf,
    format: String,
    active_index: usize,
    item_count: usize,
    node_kind: String,
}

#[derive(Debug, Clone, Copy, Default)]
struct ObservedFrameProgress {
    html: u64,
    document: u64,
}

#[derive(Debug, Clone, Copy)]
struct RuntimeSnapshot {
    rss_kib: u64,
    ui_frame: u64,
    observed: ObservedFrameProgress,
    previews: usize,
    html_surfaces: usize,
    document_surfaces: usize,
    office_workers: usize,
    document_workers: usize,
    kdv_resources: katana_ui::shell::DocumentResourceSnapshotForTest,
    frames: usize,
    textures: usize,
    cache_entries: usize,
}

struct ActiveRecording {
    output_name: String,
    format: VideoFormat,
    fps: u32,
    frame_dir: TempDir,
    next_frame_index: u32,
    frame_time_accumulator: f64,
}

impl ActiveRecording {
    fn new(output_name: String, format: VideoFormat, fps: u32) -> Result<Self> {
        let frame_dir = tempfile::Builder::new()
            .prefix("katana-video-frames-")
            .tempdir()
            .context("failed to create temp frame directory for recording")?;
        Ok(Self {
            output_name,
            format,
            fps: fps.max(1),
            frame_dir,
            next_frame_index: 0,
            frame_time_accumulator: 0.0,
        })
    }

    fn extension(&self) -> &'static str {
        match self.format {
            VideoFormat::Webm => "webm",
            VideoFormat::Mp4 => "mp4",
        }
    }

    fn should_capture_this_tick(&mut self, delta_seconds: f64) -> bool {
        self.frame_time_accumulator += delta_seconds;
        let frame_interval = 1.0 / self.fps.max(1) as f64;
        if self.frame_time_accumulator + f64::EPSILON >= frame_interval {
            self.frame_time_accumulator -= frame_interval;
            true
        } else {
            false
        }
    }

    fn capture_frame(&mut self, harness: &mut Harness<'_, KatanaApp>) -> Result<()> {
        let frame_path = self
            .frame_dir
            .path()
            .join(format!("frame_{:06}.png", self.next_frame_index));
        let image = harness
            .render()
            .map_err(|e| anyhow::anyhow!("render failed during recording: {e}"))?;
        image
            .save(&frame_path)
            .with_context(|| format!("failed to save frame {}", frame_path.display()))?;
        self.next_frame_index += 1;
        Ok(())
    }
}

struct Execution<'a> {
    harness: Harness<'a, KatanaApp>,
    recording: Option<ActiveRecording>,
    output_dir: PathBuf,
    workspace_dir_for_lookup: Option<PathBuf>,
    auto_select_first_file: bool,
    http_server: Option<FixtureHttpServer>,
    memory_observer: MemoryObserver,
    observed_frames: ObservedFrameProgress,
    runtime_snapshots: HashMap<String, RuntimeSnapshot>,
    step_index: usize,
}
#[cfg(test)]
mod test_access;
#[cfg(test)]
use test_access::*;
mod bootstrap;
pub use bootstrap::run;
mod app_action;
mod browser_assertions;
mod browser_checks;
mod browser_frames;
mod browser_input;
mod browser_open;
mod color_target;
mod command_palette;
mod diff_review;
mod dispatch;
mod document_actions;
mod document_checks;
mod document_frames;
mod document_navigation;
mod drag;
mod drag_step;
mod editor;
#[cfg(test)]
#[path = "executor_image_tests.rs"]
mod executor_image_tests;
mod file_open;
mod frame_progress;
mod image_readiness;
mod initial_frames;
mod input;
mod lifecycle;
mod mixed_documents;
mod navigation;
mod open_url;
mod pointer_actions;
mod preview_geometry;
mod recording;
mod runtime_checks;
mod runtime_metrics;
mod screenshot_checks;
mod scroll;
mod search;
mod search_actions;
mod settings;
mod tab_actions;
mod typography;
mod video;
mod viewport;
mod window_input;
mod workspace;

#[cfg(test)]
mod tests {
    include!("executor_harness/input_tests.rs");
    include!("executor_harness/frame_tests.rs");
}
