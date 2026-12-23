use super::frame_progress::step_opens_document;
use super::*;

pub fn run(
    steps: &[Step],
    fixture: &Fixture,
    config_dir: &Path,
    workspace_dir: Option<&Path>,
    output_dir: &Path,
    memory_diagnostics: bool,
) -> Result<()> {
    let launch = steps.iter().find_map(|s| {
        if let Step::Launch(ls) = s {
            Some(ls)
        } else {
            None
        }
    });
    let (width, height) = match launch {
        Some(launch) => launch.viewport_size()?,
        None => (1728.0, 1117.0),
    };

    ensure!(
        width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0,
        "logical viewport dimensions must be positive and finite"
    );
    let locale = fixture.settings.locale.as_deref().unwrap_or("en");
    katana_ui::i18n::I18nOps::set_language(locale);
    let auto_select_first_file = !steps.iter().any(step_opens_document);

    let settings_path = config_dir.join("settings.json");
    let workspace_dir_owned = workspace_dir.map(|p| p.to_path_buf());
    let workspace_dir_for_lookup = workspace_dir_owned.clone();
    let output_dir = output_dir.to_path_buf();
    let http_server = fixture
        .http_server
        .as_ref()
        .map(|config| {
            let root = workspace_dir.context("HTTP fixture requires a workspace directory")?;
            FixtureHttpServer::start(root, config)
        })
        .transpose()?;

    let mut harness = Harness::builder()
        .with_size(egui::vec2(width, height))
        .with_pixels_per_point(HARNESS_PIXELS_PER_POINT)
        .build_eframe(move |cc| {
            use katana_core::{ai::AiProviderRegistry, plugin::PluginRegistry};
            use katana_platform::SettingsService;

            let preset = katana_core::markdown::color_preset::DiagramColorPreset::current();
            katana_ui::font_loader::SystemFontLoader::setup_fonts(&cc.egui_ctx, preset, None, None);
            katana_ui::svg_loader::KatanaSvgLoader::install(&cc.egui_ctx);

            let repo = katana_platform::JsonFileRepository::new(settings_path.clone());
            let settings = SettingsService::new(Box::new(repo));
            let icon_pack = settings.settings().theme.icon_pack.clone();
            let icon_settings = settings.settings().icon.clone();
            katana_ui::IconRegistry::install_pack_by_id(&cc.egui_ctx, &icon_pack, &icon_settings);

            let mut state = AppState::new(
                AiProviderRegistry::new(),
                PluginRegistry::new(),
                settings,
                std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
            );
            state.config.settings.settings_mut().terms_accepted_version =
                Some(katana_ui::about_info::APP_VERSION.to_string());
            state
                .config
                .settings
                .settings_mut()
                .updates
                .previous_app_version = Some(katana_ui::about_info::APP_VERSION.to_string());
            state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(
                Box::new(katana_platform::workspace::InMemoryWorkspaceRepository::default()),
            );
            let _ = state.config.try_save_settings();
            let mut app = KatanaApp::new(state);
            app.skip_splash();
            app.disable_update_check_for_test();
            app.disable_changelog_popup_for_test();
            if let Some(ref dir) = workspace_dir_owned {
                app.trigger_action(AppAction::OpenWorkspace(dir.clone()));
            }
            app
        });

    for _ in 0..10 {
        harness.step();
    }
    if let Some(show_controls) = fixture.settings.preview_show_diagram_controls {
        harness.ctx.data_mut(|data| {
            data.insert_temp(
                egui::Id::unique("katana_preview_diagram_controls"),
                show_controls,
            );
        });
    }
    let recording: Option<ActiveRecording> = None;
    let observed_frames = ObservedFrameProgress::default();
    let runtime_snapshots = HashMap::<String, RuntimeSnapshot>::new();
    let memory_observer = MemoryObserver::new(memory_diagnostics, &output_dir)?;

    let mut session = Execution {
        harness,
        recording,
        output_dir,
        workspace_dir_for_lookup,
        auto_select_first_file,
        http_server,
        memory_observer,
        observed_frames,
        runtime_snapshots,
        step_index: 0,
    };
    for (i, step) in steps.iter().enumerate() {
        let label = match step {
            Step::Launch(_) => "launch",
            Step::Wait(_) => "wait",
            Step::Screenshot(_) => "screenshot",
            Step::AssertScreenshotChanged(_) => "assert_screenshot_changed",
            Step::AssertScreenshotContainsRgb(_) => "assert_screenshot_contains_rgb",
            Step::RecordStart(_) => "record_start",
            Step::RecordStop(_) => "record_stop",
            Step::Scroll(_) => "scroll",
            Step::ExportPng(_) => "export_png",
            Step::OpenFile(_) => "open_file",
            Step::OpenWorkspace(_) => "open_workspace",
            Step::AssertActiveDocument(_) => "assert_active_document",
            Step::AssertDocumentFrame(_) => "assert_document_frame",
            Step::AssertHtmlBrowserOrigin(_) => "assert_html_browser_origin",
            Step::AssertHtmlBrowserFrameContainsRgb(_) => "assert_html_browser_frame_contains_rgb",
            Step::AssertHtmlBrowserViewportMatchesDisplayRect => {
                "assert_html_browser_viewport_matches_display_rect"
            }
            Step::AssertHtmlBrowserDisplayCornersRgb(_) => {
                "assert_html_browser_display_corners_rgb"
            }
            Step::AssertHttpRequests(_) => "assert_http_requests",
            Step::AssertUrlHistory(_) => "assert_url_history",
            Step::AssertDiffReview(_) => "assert_diff_review",
            Step::RecordRuntimeSnapshot(_) => "record_runtime_snapshot",
            Step::RecordPreviewGeometry(_) => "record_preview_geometry",
            Step::RecordTypography(_) => "record_typography",
            Step::AssertRuntimeSnapshot(_) => "assert_runtime_snapshot",
            Step::Action(_) => "action",
            Step::Drag(_) => "drag",
            Step::Quit => "quit",
        };
        println!("step {}/{}: {label}", i + 1, steps.len());
        let operation_started = Instant::now();

        session.step_index = i;
        if !session.execute(step)? {
            continue;
        }
        println!(
            "completed step {}/{} elapsed_ns={}",
            i + 1,
            steps.len(),
            operation_started.elapsed().as_nanos()
        );
    }
    if session.recording.is_some() {
        bail!("record_start was called but record_stop was not reached");
    }

    Ok(())
}
