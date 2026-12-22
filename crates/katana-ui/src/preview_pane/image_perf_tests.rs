use super::ImagePerf;
use crate::preview_pane::local_image_loader::LocalImageLoader;
use crate::preview_pane::{ImageLogicOps, ViewerState};
use eframe::egui;
use std::collections::HashSet;
use std::time::{Duration, Instant};

#[path = "image_perf_helpers.rs"]
mod image_perf_helpers;
use image_perf_helpers::settle_trace_frames;

const CHILD: &str = "KATANA_IMAGE_PERF_CHILD";
const TEST: &str = "preview_pane::image_perf::tests::debug_controls_real_png_pipeline_stages";
const TRACE_IMAGE_WIDTH: u32 = 8;
const TRACE_IMAGE_HEIGHT: u32 = 8;
const TRACE_PIXEL: [u8; 4] = [19, 83, 167, u8::MAX];
const READY_TIMEOUT: Duration = Duration::from_secs(5);
const STABLE_FRAMES: u32 = 4;
const TRACE_IMAGE_INDEX: usize = 0;
const NO_SETTLED_FRAMES: u32 = 0;
const SETTLED_FRAME_STEP: u32 = 1;
const FIRST_SETTLED_FRAME: u32 = 1;

#[test]
fn debug_controls_real_png_pipeline_stages() {
    if std::env::var_os(CHILD).is_some() {
        run_real_png();
        return;
    }
    /* WHY: 子プロセスは親のロックを共有しないため、起動元で並行する監視の再構成を防ぐ。 */
    #[cfg(target_os = "macos")]
    let _watch_guard = crate::test_render_env::RenderEnvLock::lock();
    for enabled in [false, true] {
        let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", TEST, "--nocapture"])
            .env(CHILD, "1")
            .env("DEBUG", enabled.to_string())
            .output()
            .expect("isolated image trace child");
        assert!(
            output.status.success(),
            "child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let log = String::from_utf8(output.stderr).expect("UTF-8 trace");
        assert_eq!(log.contains("event=image_perf"), enabled, "{log}");
        if enabled {
            assert_stages(&log);
        }
    }
}

fn assert_stages(log: &str) {
    assert_stage_names(log);
    assert!(log.contains("monotonic_us="));
    assert!(log.contains("owner=") && log.contains("generation=0 revision=0"));
    assert_eq!(
        transition_request_keys(log, "texture_cpu_queued"),
        transition_request_keys(log, "mesh_added")
    );
    assert!(log.contains("gpu_complete=false"));
}

fn assert_stage_names(log: &str) {
    for stage in [
        "selection",
        "watch_queue_attempt",
        "watch_queued",
        "watch_start",
        "watch_end",
        "decode_queue_attempt",
        "decode_queued",
        "decode_start",
        "file_open_begin",
        "file_open_end",
        "read_begin",
        "read_end",
        "raster_decode_end",
        "decode_end",
        "result_collected",
        "texture_cpu_queued",
        "mesh_added",
    ] {
        assert!(
            log.contains(&format!("stage={stage} ")),
            "missing {stage}: {log}"
        );
    }
}

fn transition_identities<'a>(log: &'a str, stage: &str) -> HashSet<&'a str> {
    let marker = format!("stage={stage} ");
    let mut identities = HashSet::new();
    for line in log.lines().filter(|line| line.contains(&marker)) {
        let (_, identity) = line
            .split_once(" path=")
            .expect("path and full request identity");
        /* WHY: revision更新による別textureは許容し、同一要求の重複通知を拒否する。 */
        assert!(identities.insert(identity), "duplicate {stage}: {line}");
    }
    assert!(!identities.is_empty(), "missing {stage}");
    identities
}

fn transition_request_keys(log: &str, stage: &str) -> HashSet<String> {
    transition_identities(log, stage)
        .into_iter()
        .map(|identity| {
            identity
                .split_whitespace()
                .filter(|token| !token.starts_with("revision="))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

#[test]
fn transition_request_keys_reject_different_textures() {
    let queued = concat!(
        "event=image_perf stage=texture_cpu_queued path=\"trace.png\" ",
        "owner=1 generation=0 revision=0 texture=Some(1) gpu_complete=false\n"
    );
    let mesh = concat!(
        "event=image_perf stage=mesh_added path=\"trace.png\" ",
        "owner=1 generation=0 revision=2 texture=Some(2) gpu_complete=false\n"
    );
    assert_ne!(
        transition_request_keys(queued, "texture_cpu_queued"),
        transition_request_keys(mesh, "mesh_added")
    );
}

fn run_real_png() {
    let (_directory, path) = create_trace_fixture();
    run_trace_frames(&path);
}

fn create_trace_fixture() -> (tempfile::TempDir, std::path::PathBuf) {
    let directory = tempfile::tempdir().expect("PNG fixture directory");
    let path = directory.path().join("trace-input.png");
    image::RgbaImage::from_pixel(
        TRACE_IMAGE_WIDTH,
        TRACE_IMAGE_HEIGHT,
        image::Rgba(TRACE_PIXEL),
    )
    .save(&path)
    .expect("real PNG");
    (directory, path)
}

fn run_trace_frames(path: &std::path::Path) {
    ImagePerf::selection(path, true);
    let context = egui::Context::default();
    let loader = LocalImageLoader::default();
    let mut state = ViewerState::default();
    let deadline = Instant::now() + READY_TIMEOUT;
    settle_trace_frames(&context, path, &loader, &mut state, deadline);
}

fn has_texture(shape: &egui::epaint::Shape, texture: egui::TextureId) -> bool {
    match shape {
        egui::epaint::Shape::Mesh(mesh) => mesh.texture_id == texture,
        egui::epaint::Shape::Vec(shapes) => shapes.iter().any(|shape| has_texture(shape, texture)),
        _ => false,
    }
}
