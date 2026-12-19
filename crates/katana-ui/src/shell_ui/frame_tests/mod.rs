use super::*;

use crate::app_state::{AppState, ScrollSource};
use crate::preview_pane::PreviewPane;
use crate::views::panels::preview::PreviewLogicOps;
use katana_platform::PaneOrder;

use eframe::egui::{self, Rect, pos2};
use egui::containers::panel::PanelState;
use egui::load::{BytesLoadResult, BytesLoader, LoadError};
use katana_core::{document::Document, workspace::TreeEntry};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

pub(crate) const PREVIEW_CONTENT_PADDING: f32 = 12.0;

fn test_context() -> crate::test_ui::Context {
    let ctx = crate::test_ui::Context::default();
    let fonts =
        crate::font_loader::SystemFontLoader::build_font_definitions(&[], &[], &[], None, None);
    ctx.set_fonts(fonts.into_inner());
    ctx
}

fn test_input(size: egui::Vec2) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
        ..Default::default()
    }
}

mod bounds;
mod cache;
mod drop_queue;
mod explorer;
mod heartbeat;
mod initial;
mod preview;
mod render;
mod scroll;
mod table;
mod width;
mod wrap;

use preview::*;
use render::*;
fn verify_child(output: std::process::Output) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "child heartbeat test failed: stdout={stdout} stderr={stderr}"
    );
}
#[test]
fn terms_modal_advances_startup_heartbeat_without_acceptance() {
    const CHILD_SENTINEL: &str = "KATANA_UI_TERMS_HEARTBEAT_CHILD_V1";
    if std::env::var_os(CHILD_SENTINEL).as_deref() == Some(std::ffi::OsStr::new("1")) {
        heartbeat::terms_child();
        return;
    }

    let heartbeat = tempfile::NamedTempFile::new().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "shell_ui::tests::terms_modal_advances_startup_heartbeat_without_acceptance",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("KATANA_STARTUP_HEARTBEAT", heartbeat.path())
        .env("DEBUG", "true")
        .env(CHILD_SENTINEL, "1")
        .output()
        .unwrap();
    verify_child(output);
}
#[test]
fn startup_heartbeat_diagnostics_are_disabled_without_heartbeat_env_in_child_process() {
    const CHILD_SENTINEL: &str = "KATANA_UI_STARTUP_HEARTBEAT_OFF_CHILD_V1";
    if std::env::var_os(CHILD_SENTINEL).as_deref() == Some(std::ffi::OsStr::new("1")) {
        heartbeat::quiet_child();
        return;
    }

    let trace = tempfile::NamedTempFile::new().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "shell_ui::tests::startup_heartbeat_diagnostics_are_disabled_without_heartbeat_env_in_child_process",
                "--nocapture",
                "--test-threads=1",
            ])
            .env_remove("KATANA_STARTUP_HEARTBEAT")
            .env("DEBUG", "true")
            .env("KATANA_STARTUP_HEARTBEAT_OFF_TRACE", trace.path())
            .env(CHILD_SENTINEL, "1")
            .output()
            .unwrap();
    verify_child(output);
}
#[test]
fn startup_heartbeat_writes_without_diagnostics_when_debug_is_disabled_in_child_process() {
    const CHILD_SENTINEL: &str = "KATANA_UI_STARTUP_HEARTBEAT_NO_DEBUG_CHILD_V1";
    if std::env::var_os(CHILD_SENTINEL).as_deref() == Some(std::ffi::OsStr::new("1")) {
        let heartbeat_path = PathBuf::from(
            std::env::var_os("KATANA_STARTUP_HEARTBEAT").expect("heartbeat path must be provided"),
        );
        heartbeat::quiet_child();
        assert_eq!(
            std::fs::read_to_string(heartbeat_path).unwrap(),
            "first-frame\nframe=1\n"
        );
        return;
    }

    let heartbeat = tempfile::NamedTempFile::new().unwrap();
    let trace = tempfile::NamedTempFile::new().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "shell_ui::tests::startup_heartbeat_writes_without_diagnostics_when_debug_is_disabled_in_child_process",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("KATANA_STARTUP_HEARTBEAT", heartbeat.path())
            .env_remove("DEBUG")
            .env("KATANA_STARTUP_HEARTBEAT_OFF_TRACE", trace.path())
            .env(CHILD_SENTINEL, "1")
            .output()
            .unwrap();
    verify_child(output);
}

const FRAME_SIZE: egui::Vec2 = egui::vec2(1200., 800.);
const SETTLE_FRAMES: usize = 3;
