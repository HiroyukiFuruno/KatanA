use super::*;
use eframe::App as _;
fn heartbeat_frame(path: &Path) -> Option<u64> {
    std::fs::read_to_string(path)
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("frame=")?.parse::<u64>().ok())
}

fn trace_field_u64(line: &str, field: &str) -> Option<u64> {
    let value = line
        .split_once(&format!("{field}="))?
        .1
        .split_whitespace()
        .next()?;
    let value = value.strip_prefix("Some(").unwrap_or(value);
    let value = value.strip_suffix(')').unwrap_or(value);
    value.parse().ok()
}

fn frame_key(line: &str) -> (u64, u64) {
    (
        trace_field_u64(line, "heartbeat_frame").unwrap(),
        trace_field_u64(line, "cumulative_pass_nr").unwrap(),
    )
}
fn assert_startup_diagnostic_trace(trace: &str) {
    let begin_frames: Vec<_> = trace
        .lines()
        .filter(|line| line.contains("event=\"startup_heartbeat_frame_begin\""))
        .map(frame_key)
        .collect();
    let end_lines: Vec<_> = trace
        .lines()
        .filter(|line| line.contains("event=\"startup_heartbeat_frame_end\""))
        .collect();
    let end_frames: Vec<_> = end_lines.iter().copied().map(frame_key).collect();
    assert!(!begin_frames.is_empty());
    assert_eq!(begin_frames, end_frames);
    for line in end_lines {
        let prepared = trace_field_u64(line, "prepared_elapsed_us").unwrap();
        let panels = trace_field_u64(line, "panels_elapsed_us").unwrap();
        let ui = trace_field_u64(line, "ui_elapsed_us").unwrap();
        let frame = trace_field_u64(line, "frame_elapsed_us").unwrap();
        let record = trace_field_u64(line, "heartbeat_record_us").unwrap();
        assert!(prepared <= panels && panels <= ui && ui <= frame);
        assert!(record <= frame);
    }
}

fn terms_app() -> KatanaApp {
    let mut app_state = AppState::new(
        Default::default(),
        Default::default(),
        Default::default(),
        Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    app_state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
        katana_platform::workspace::InMemoryWorkspaceRepository::default(),
    ));
    KatanaApp::new(app_state)
}
fn advance_modal(heartbeat_path: &Path) {
    let ctx = test_context();
    let mut app = terms_app();
    let mut frame = eframe::Frame::_new_kittest();

    let _ = ctx.run_ui(test_input(FRAME_SIZE), |ui| {
        app.ui(ui, &mut frame);
    });
    let first_frame =
        heartbeat_frame(heartbeat_path).expect("Terms modal must paint a first frame");

    const MAX_FRAMES: usize = 2_000;
    for _ in 0..MAX_FRAMES {
        std::thread::yield_now();
        let _ = ctx.run_ui(test_input(FRAME_SIZE), |ui| {
            app.ui(ui, &mut frame);
        });
        if let Some(current_frame) = heartbeat_frame(heartbeat_path)
            && current_frame > first_frame
        {
            assert_unaccepted(&app);
            return;
        }
    }

    panic!("Terms modal heartbeat did not advance within the frame bound");
}
fn assert_unaccepted(app: &KatanaApp) {
    assert!(
        app.state
            .config
            .settings
            .settings()
            .terms_accepted_version
            .is_none()
    );
}
pub(super) fn terms_child() {
    let heartbeat_path = PathBuf::from(
        std::env::var_os("KATANA_STARTUP_HEARTBEAT")
            .expect("child heartbeat path must be provided"),
    );
    let trace_path = heartbeat_path.with_extension("trace.log");
    let trace_file = std::fs::File::create(&trace_path).unwrap();
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(trace_file)
        .try_init()
        .expect("child tracing subscriber must initialize");
    advance_modal(&heartbeat_path);
    let trace = std::fs::read_to_string(trace_path).unwrap();
    assert!(trace.contains("event=\"startup_heartbeat_frame_begin\""));
    assert!(trace.contains("event=\"startup_heartbeat_frame_end\""));
    assert!(trace.contains("heartbeat_record_us="));
    assert!(trace.contains("heartbeat_record_called=true"));
    assert!(trace.contains("prepared_elapsed_us="));
    assert!(trace.contains("panels_elapsed_us="));
    assert!(trace.contains("viewport_minimized="));
    assert!(trace.contains("repaint_causes="));
    assert_startup_diagnostic_trace(&trace);
}
pub(super) fn quiet_child() {
    let trace_path = PathBuf::from(
        std::env::var_os("KATANA_STARTUP_HEARTBEAT_OFF_TRACE")
            .expect("disabled heartbeat trace path must be provided"),
    );
    let trace_file = std::fs::File::create(&trace_path).unwrap();
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(trace_file)
        .try_init()
        .expect("child tracing subscriber must initialize");

    let ctx = test_context();
    let frame = eframe::Frame::_new_kittest();
    let mut diagnostics = crate::startup_heartbeat::StartupHeartbeat::begin_frame(&ctx, &frame);
    assert!(diagnostics.is_none());
    crate::startup_heartbeat::StartupHeartbeat::mark_prepared(&mut diagnostics);
    crate::startup_heartbeat::StartupHeartbeat::mark_panels(&mut diagnostics);
    crate::startup_heartbeat::StartupHeartbeat::record_completed_frame_with_diagnostics(
        diagnostics,
    );

    let trace = std::fs::read_to_string(trace_path).unwrap();
    assert!(!trace.contains("startup_heartbeat_frame_begin"));
    assert!(!trace.contains("startup_heartbeat_frame_end"));
}
