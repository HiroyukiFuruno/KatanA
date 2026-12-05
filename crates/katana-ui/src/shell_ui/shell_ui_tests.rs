#[cfg(test)]
mod tests {
    use super::*;

    use crate::app_state::{AppState, ScrollSource};
    use crate::preview_pane::PreviewPane;
    use crate::views::panels::preview::PreviewLogicOps;
    use katana_platform::PaneOrder;

    use eframe::egui::{self, pos2, Rect};
    use egui::containers::panel::PanelState;
    use eframe::App as _;
    use egui::load::{BytesLoadResult, BytesLoader, LoadError};
    use katana_core::{document::Document, workspace::TreeEntry};
    use std::path::{Path, PathBuf};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    pub(crate) const PREVIEW_CONTENT_PADDING: f32 = 12.0;

    fn test_context() -> crate::test_ui::Context {
        let ctx = crate::test_ui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        let md_prop = fonts
            .families
            .get(&egui::FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        let md_mono = fonts
            .families
            .get(&egui::FontFamily::Monospace)
            .cloned()
            .unwrap_or_default();
        fonts.families.insert(
            egui::FontFamily::Name("MarkdownProportional".into()),
            md_prop,
        );
        fonts
            .families
            .insert(egui::FontFamily::Name("MarkdownMonospace".into()), md_mono);
        ctx.set_fonts(fonts);
        ctx
    }

    fn test_input(size: egui::Vec2) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
            ..Default::default()
        }
    }

    fn heartbeat_frame(path: &Path) -> Option<u64> {
        std::fs::read_to_string(path).ok()?.lines().find_map(|line| {
            line.strip_prefix("frame=")?.parse::<u64>().ok()
        })
    }

    fn trace_field_u64(line: &str, field: &str) -> Option<u64> {
        let value = line.split_once(&format!("{field}="))?.1.split_whitespace().next()?;
        let value = value.strip_prefix("Some(").unwrap_or(value);
        let value = value.strip_suffix(')').unwrap_or(value);
        value.parse().ok()
    }

    fn assert_startup_diagnostic_trace(trace: &str) {
        let begin_frames: Vec<_> = trace
            .lines()
            .filter(|line| line.contains("event=\"startup_heartbeat_frame_begin\""))
            .map(|line| (
                trace_field_u64(line, "heartbeat_frame").unwrap(),
                trace_field_u64(line, "cumulative_pass_nr").unwrap(),
            ))
            .collect();
        let end_lines: Vec<_> = trace
            .lines()
            .filter(|line| line.contains("event=\"startup_heartbeat_frame_end\""))
            .collect();
        let end_frames: Vec<_> = end_lines
            .iter()
            .map(|line| (
                trace_field_u64(line, "heartbeat_frame").unwrap(),
                trace_field_u64(line, "cumulative_pass_nr").unwrap(),
            ))
            .collect();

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

    fn flatten_shapes<'a>(
        shapes: impl IntoIterator<Item = &'a egui::epaint::ClippedShape>,
    ) -> Vec<&'a egui::epaint::Shape> {
        fn visit<'a>(shape: &'a egui::epaint::Shape, acc: &mut Vec<&'a egui::epaint::Shape>) {
            match shape {
                egui::epaint::Shape::Vec(children) => {
                    for child in children {
                        visit(child, acc);
                    }
                }
                _ => acc.push(shape),
            }
        }

        let mut flat = Vec::new();
        for clipped in shapes {
            visit(&clipped.shape, &mut flat);
        }
        flat
    }

    fn state_with_active_doc(path: &std::path::Path) -> AppState {
        let mut state = AppState::new(
            Default::default(),
            Default::default(),
            Default::default(),
            std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
        );
        state
            .document
            .open_documents
            .push(Document::new(path, "# Heading\n\nBody"));
        state.document.active_doc_idx = Some(0);
        state
    }

    fn app_with_preview_doc(path: &Path, markdown: &str) -> KatanaApp {
        let mut app = KatanaApp::new(state_with_active_doc(path));
        if let Some(doc) = app.state.active_document_mut() {
            doc.buffer = markdown.to_string();
        }
        let mut pane = PreviewPane::default();
        let cache = app.state.config.cache.clone();
        let concurrency = app
            .state
            .config
            .settings
            .settings()
            .performance
            .resolved_diagram_concurrency();
        pane.full_render(markdown, path, cache, false, concurrency);
        pane.wait_for_renders();
        app.tab_previews.push(crate::shell::TabPreviewCache {
            path: path.to_path_buf(),
            pane,
            hash: 0,
        });
        app
    }

    fn app_for_drop_tests() -> KatanaApp {
        let mut state = AppState::new(
            Default::default(),
            Default::default(),
            Default::default(),
            std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
        );
        state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(Box::new(
            katana_platform::workspace::InMemoryWorkspaceRepository::default(),
        ));
        KatanaApp::new(state)
    }

    #[test]
    fn terms_modal_advances_startup_heartbeat_without_acceptance() {
        const CHILD_SENTINEL: &str = "KATANA_UI_TERMS_HEARTBEAT_CHILD_V1";
        if std::env::var_os(CHILD_SENTINEL).as_deref() == Some(std::ffi::OsStr::new("1")) {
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
            let ctx = test_context();
            let mut app_state = AppState::new(
                Default::default(),
                Default::default(),
                Default::default(),
                Arc::new(katana_platform::InMemoryCacheService::default()),
            );
            app_state.global_workspace = katana_platform::workspace::GlobalWorkspaceService::new(
                Box::new(katana_platform::workspace::InMemoryWorkspaceRepository::default()),
            );
            let mut app = KatanaApp::new(app_state);
            let mut frame = eframe::Frame::_new_kittest();

            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ui| {
                app.ui(ui, &mut frame);
            });
            let first_frame = heartbeat_frame(&heartbeat_path)
                .expect("Terms modal must paint a first frame");

            let mut progressed = None;
            for _ in 0..2_000 {
                std::thread::yield_now();
                let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ui| {
                    app.ui(ui, &mut frame);
                });
                if let Some(current_frame) = heartbeat_frame(&heartbeat_path)
                    && current_frame > first_frame
                {
                    progressed = Some(current_frame);
                    break;
                }
            }

            assert!(
                progressed.is_some(),
                "Terms modal heartbeat did not advance within the frame bound"
            );
            assert!(app.state.config.settings.settings().terms_accepted_version.is_none());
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
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "child UI heartbeat test failed: stdout={stdout} stderr={stderr}"
        );
    }

    #[test]
    fn startup_heartbeat_diagnostics_are_disabled_without_heartbeat_env_in_child_process() {
        const CHILD_SENTINEL: &str = "KATANA_UI_STARTUP_HEARTBEAT_OFF_CHILD_V1";
        if std::env::var_os(CHILD_SENTINEL).as_deref() == Some(std::ffi::OsStr::new("1")) {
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
            let mut diagnostics =
                crate::startup_heartbeat::StartupHeartbeat::begin_frame(&ctx, &frame);
            assert!(diagnostics.is_none());
            crate::startup_heartbeat::StartupHeartbeat::mark_prepared(&mut diagnostics);
            crate::startup_heartbeat::StartupHeartbeat::mark_panels(&mut diagnostics);
            crate::startup_heartbeat::StartupHeartbeat::record_completed_frame_with_diagnostics(
                diagnostics,
            );

            let trace = std::fs::read_to_string(trace_path).unwrap();
            assert!(!trace.contains("startup_heartbeat_frame_begin"));
            assert!(!trace.contains("startup_heartbeat_frame_end"));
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
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "disabled heartbeat child test failed: stdout={stdout} stderr={stderr}"
        );
    }

    #[test]
    fn startup_heartbeat_writes_without_diagnostics_when_debug_is_disabled_in_child_process() {
        const CHILD_SENTINEL: &str = "KATANA_UI_STARTUP_HEARTBEAT_NO_DEBUG_CHILD_V1";
        if std::env::var_os(CHILD_SENTINEL).as_deref() == Some(std::ffi::OsStr::new("1")) {
            let heartbeat_path = PathBuf::from(
                std::env::var_os("KATANA_STARTUP_HEARTBEAT")
                    .expect("heartbeat path must be provided"),
            );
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
            let mut diagnostics =
                crate::startup_heartbeat::StartupHeartbeat::begin_frame(&ctx, &frame);
            assert!(diagnostics.is_none());
            crate::startup_heartbeat::StartupHeartbeat::mark_prepared(&mut diagnostics);
            crate::startup_heartbeat::StartupHeartbeat::mark_panels(&mut diagnostics);
            crate::startup_heartbeat::StartupHeartbeat::record_completed_frame_with_diagnostics(
                diagnostics,
            );
            assert_eq!(std::fs::read_to_string(heartbeat_path).unwrap(), "first-frame\nframe=1\n");

            let trace = std::fs::read_to_string(trace_path).unwrap();
            assert!(!trace.contains("startup_heartbeat_frame_begin"));
            assert!(!trace.contains("startup_heartbeat_frame_end"));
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
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "heartbeat without DEBUG child test failed: stdout={stdout} stderr={stderr}"
        );
    }

    fn raw_input_with_dropped_path(path: PathBuf) -> egui::RawInput {
        egui::RawInput {
            dropped_files: vec![std::sync::Arc::new(TestDroppedFile(path))],
            ..Default::default()
        }
    }

    #[derive(Debug)]
    struct TestDroppedFile(PathBuf);

    impl egui::DroppedFile for TestDroppedFile {
        fn path(&self) -> &std::path::Path {
            &self.0
        }

        fn bytes(&self) -> Result<Vec<u8>, String> {
            std::fs::read(&self.0).map_err(|error| error.to_string())
        }
    }

    #[test]
    fn dropped_file_queue_ignores_unconfigured_extension() {
        let ctx = test_context();
        let mut app = app_for_drop_tests();
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("note.rs");
        std::fs::write(&file_path, "fn main() {}").unwrap();

        let _ = ctx.run_ui(raw_input_with_dropped_path(file_path), |ctx| {
            dropped_files::DroppedFileOps::queue(&mut app, ctx);
        });

        assert!(matches!(app.pending_action, crate::app_state::AppAction::None));
    }

    #[test]
    fn dropped_file_queue_accepts_configured_extension() {
        let ctx = test_context();
        let mut app = app_for_drop_tests();
        app.state
            .config
            .settings
            .settings_mut()
            .workspace
            .visible_extensions
            .push("adr".to_string());
        let dir = tempfile::tempdir().unwrap();
        let file_path = dir.path().join("decision.adr");
        std::fs::write(&file_path, "# Decision").unwrap();

        let _ = ctx.run_ui(raw_input_with_dropped_path(file_path.clone()), |ctx| {
            dropped_files::DroppedFileOps::queue(&mut app, ctx);
        });

        assert!(matches!(
            app.pending_action,
            crate::app_state::AppAction::OpenDroppedFiles(ref paths) if paths == &vec![file_path]
        ));
    }

    struct CountingBytesLoader {
        forget_all_calls: Arc<AtomicUsize>,
    }

    impl BytesLoader for CountingBytesLoader {
        fn id(&self) -> &str {
            egui::generate_loader_id!(CountingBytesLoader)
        }

        fn load(&self, _ctx: &egui::Context, _uri: &str) -> BytesLoadResult {
            Err(LoadError::NotSupported)
        }

        fn forget(&self, _uri: &str) {}

        fn forget_all(&self) {
            self.forget_all_calls.fetch_add(1, Ordering::SeqCst);
        }

        fn byte_size(&self) -> usize {
            0
        }

        fn has_pending(&self) -> bool {
            false
        }
    }


    #[test]
    fn active_file_highlight_is_painted_before_text() {
        let ctx = test_context();
        let path = std::path::PathBuf::from("/tmp/CHANGELOG.md");
        let entry = TreeEntry::File { path: path.clone() };
        let mut action = AppAction::None;
        let mut expanded_directories = std::collections::HashSet::new();

        let output = ctx.run_ui(test_input(egui::vec2(320.0, 200.0)), |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::central_panel(&ctx.ctx().global_style()).inner_margin(0.0))
                .show(ctx, |ui| {
                    let mut render_ctx = TreeRenderContext {
                        action: &mut action,
                        depth: 0,
                        active_path: Some(path.as_path()),
                        filter_set: None,
                        expanded_directories: &mut expanded_directories,
                        disable_context_menu: false,
                        is_flat_view: false,
                        ws_root: None,
                        tab_groups: None,
                        show_vertical_line: false,
                    };
                    crate::views::panels::explorer::file_entry::FileEntryNode::new(
                        &entry,
                        &path,
                        &mut render_ctx,
                    ).show(ui);
                });
        });

        let shapes = flatten_shapes(output.shapes.iter());
        let highlight_idx = shapes.iter().position(|shape| {
            matches!(
                shape,
                egui::epaint::Shape::Rect(rect)
                    if rect.fill == ctx.global_style().visuals.selection.bg_fill
            )
        });
        let text_idx = shapes.iter().position(|shape| {
            matches!(
                shape,
                egui::epaint::Shape::Text(text)
                    if text.galley.job.text.contains("CHANGELOG.md")
            )
        });

        let highlight_idx = highlight_idx.expect("active row highlight was not painted");
        let text_idx = text_idx.expect("active row label text was not painted");

        assert!(
            highlight_idx < text_idx,
            "active row background must be behind its text, got rect index {highlight_idx} and text index {text_idx}"
        );
    }

    #[test]
    fn split_preview_left_padding_is_consistent() {
        let ctx = test_context();
        let path = PathBuf::from("/tmp/padding.md");
        let mut app = app_with_preview_doc(&path, "# PaddingHeading\n\nBody");
        let mut preview_state = None;
        let output = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                preview_state = PanelState::load(
                    ui.ctx(),
                    ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                        Some(path.as_path()),
                        "preview_panel_h_right",
                    )),
                );
            });
        });

        let preview_rect = preview_state
        .expect("preview panel rect")
        .outer_rect;
        let shapes = flatten_shapes(output.shapes.iter());
        let heading_rect = shapes
            .iter()
            .find_map(|shape| match shape {
                egui::epaint::Shape::Text(text)
                    if text.galley.job.text.contains("PaddingHeading") =>
                {
                    let rect = text.visual_bounding_rect();
                    if rect.left() >= preview_rect.left() - 1.0 {
                        Some(rect)
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .expect("heading text shape");

        let left_padding = heading_rect.left() - preview_rect.left();
        assert!(
            (left_padding - PREVIEW_CONTENT_PADDING).abs() <= 2.0,
            "preview left padding must be {}px, got {left_padding}",
            PREVIEW_CONTENT_PADDING
        );
    }

    #[test]
    fn split_preview_html_display_rect_matches_preview_panel() {
        let ctx = test_context();
        let temp_dir = tempfile::tempdir().unwrap();
        let path = temp_dir.path().join("padding.html");
        std::fs::write(&path, "<h1>PaddingHeading</h1>\n<p>Body</p>").unwrap();
        let mut state = AppState::new(
            Default::default(),
            Default::default(),
            Default::default(),
            std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
        );
        state
            .document
            .open_documents
            .push(katana_core::document::Document::new(
                &path,
                "<h1>PaddingHeading</h1>\n<p>Body</p>",
            ));
        state.document.active_doc_idx = Some(0);
        let mut app = KatanaApp::new(state);
        app.refresh_preview(path.as_path(), "<h1>PaddingHeading</h1>\n<p>Body</p>");
        let mut preview_state = None;

        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                preview_state = PanelState::load(
                    ui.ctx(),
                    ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                        Some(path.as_path()),
                        "preview_panel_h_right",
                    )),
                );
            });
        });

        let pane = app
            .tab_previews
            .iter()
            .find(|preview| preview.path == path)
            .expect("expected active html tab preview");
        assert!(pane.pane.has_html_browser());

        let preview_rect = preview_state
        .expect("preview panel rect")
        .outer_rect;
        let browser_rect = app
            .html_browser_display_rect_for_test()
            .expect("html browser display rect");

        assert!(
            (browser_rect.left() - preview_rect.left()).abs() <= 1.0,
            "html browser left edge should match preview panel left edge, got diff {}",
            (browser_rect.left() - preview_rect.left()).abs()
        );
        assert!(
            (browser_rect.top() - preview_rect.top()).abs() <= 1.0,
            "html browser top edge should match preview panel top edge, got diff {}",
            (browser_rect.top() - preview_rect.top()).abs()
        );
        assert!(
            (browser_rect.width() - preview_rect.width()).abs() <= 1.0,
            "html browser width should match preview panel width, got diff {}",
            (browser_rect.width() - preview_rect.width()).abs()
        );
        assert!(
            (browser_rect.height() - preview_rect.height()).abs() <= 1.0,
            "html browser height should match preview panel height, got diff {}",
            (browser_rect.height() - preview_rect.height()).abs()
        );
    }

    #[test]
    fn new_horizontal_split_starts_at_half_width_even_if_another_tab_has_panel_state() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/active.md");
        let stale = PathBuf::from("/tmp/stale.md");
        let mut app = app_with_preview_doc(&active, "Body");
        let mut preview_state = None;

        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();
                ui.ctx().data_mut(|data| {
                    data.insert_persisted(
                        ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                            Some(stale.as_path()),
                            "preview_panel_h_right",
                        )),
                        PanelState {
                            outer_rect: Rect::from_min_size(
                                pos2(0.0, 0.0),
                                egui::vec2(240.0, 800.0),
                            ),
                        },
                    );
                });

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                preview_state = PanelState::load(
                    ui.ctx(),
                    ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                        Some(active.as_path()),
                        "preview_panel_h_right",
                    )),
                );
            });
        });

        let preview_rect = preview_state
        .expect("preview panel rect")
        .outer_rect;
        assert!(
            preview_rect.width() >= 500.0 && preview_rect.width() <= 650.0,
            "fresh horizontal split must ignore stale panel state and stay in a sane range, got {}",
            preview_rect.width()
        );
    }

    #[test]
    fn horizontal_split_width_stays_stable_across_initial_frames() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/active.md");
        let mut app = app_with_preview_doc(&active, "# Title\n\nBody");
        let mut first_state = None;

        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                first_state = PanelState::load(
                    ui.ctx(),
                    ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                        Some(active.as_path()),
                        "preview_panel_h_right",
                    )),
                );
            });
        });
        let first_rect = first_state
        .expect("preview panel rect after first frame")
        .outer_rect;

        let mut second_state = None;
        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                second_state = PanelState::load(
                    ui.ctx(),
                    ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                        Some(active.as_path()),
                        "preview_panel_h_right",
                    )),
                );
            });
        });
        let second_rect = second_state
        .expect("preview panel rect after second frame")
        .outer_rect;

        assert!(
            first_rect.width() >= 500.0 && first_rect.width() <= 650.0,
            "first frame must stay in a sane width range, got {}",
            first_rect.width()
        );
        assert!(
            (second_rect.width() - first_rect.width()).abs() <= 40.0,
            "horizontal split width must remain stable across frames, first={} second={}",
            first_rect.width(),
            second_rect.width()
        );
    }

    #[test]
    fn horizontal_split_width_stays_stable_with_readme_like_preview_content() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/readme.md");
        let markdown = concat!(
            "# KatanA Desktop\n\n",
            "> Note: On macOS Sequoia (15.x), Gatekeeper requires this command for apps not notarized with Apple.\n",
            "> Alternatively, go to System Settings -> Privacy & Security -> \"Open Anyway\" after the first launch attempt.\n\n",
            "Current Status\n\n",
            "KatanA Desktop is under active development. See the Releases page for the latest version and changelog.\n"
        );
        let mut app = app_with_preview_doc(&active, markdown);
        let mut first_state = None;

        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                first_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_h_right"),
                ));
            });
        });
        let first_rect = first_state
        .expect("preview panel rect after first frame")
        .outer_rect;

        let mut second_state = None;
        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                second_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_h_right"),
                ));
            });
        });
        let second_rect = second_state
        .expect("preview panel rect after second frame")
        .outer_rect;

        assert!(
            first_rect.width() >= 500.0 && first_rect.width() <= 650.0,
            "first frame must stay in a sane width range, got {}",
            first_rect.width()
        );
        assert!(
            (second_rect.width() - first_rect.width()).abs() <= 40.0,
            "horizontal split width must remain stable with README-like preview content, first={} second={}",
            first_rect.width(),
            second_rect.width()
        );
    }

    #[test]
    fn horizontal_split_width_stays_stable_with_changelog_like_list_content() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/changelog.md");
        let markdown = concat!(
            "## Fixes\n\n",
            "- Dark theme DrawIO contrast fix using `drawio_label_color`\n",
            "- Fixed Mermaid.js asset lookup when launched from `.dmg/.app`\n",
            "- Stabilized i18n tests under parallel execution\n\n",
            "## Improvements\n\n",
            "- Added cached Mermaid.js renderer asset updates\n",
            "- Extracted `CHANNEL_MAX`, `LUMA_R/G/B`, and `RENDER_POLL_INTERVAL_MS`\n"
        );
        let mut app = app_with_preview_doc(&active, markdown);
        let mut first_state = None;

        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                first_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_h_right"),
                ));
            });
        });
        let first_rect = first_state
        .expect("preview panel rect after first frame")
        .outer_rect;

        let mut second_state = None;
        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                second_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_h_right"),
                ));
            });
        });
        let second_rect = second_state
        .expect("preview panel rect after second frame")
        .outer_rect;

        assert!(
            first_rect.width() >= 500.0 && first_rect.width() <= 650.0,
            "first frame must stay in a sane width range, got {}",
            first_rect.width()
        );
        assert!(
            (second_rect.width() - first_rect.width()).abs() <= 40.0,
            "horizontal split width must remain stable with changelog-like list content, first={} second={}",
            first_rect.width(),
            second_rect.width()
        );
    }

    /// Ratchet Bug regression: set_min_width inside ScrollArea pushes parent panel wider each frame.
    /// This test runs 10 frames with a table and asserts width stays stable.
    #[test]
    fn horizontal_split_width_stays_stable_with_table_content_multi_frame() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/table_ratchet.md");
        let markdown = concat!(
            "# Table Test\n\n",
            "| Header A | Header B | Header C |\n",
            "|----------|----------|----------|\n",
            "| Cell 1   | Cell 2   | Cell 3   |\n",
            "| Cell 4   | Cell 5   | Cell 6   |\n",
            "| Cell 7   | Cell 8   | Cell 9   |\n\n",
            "Some text after the table.\n"
        );
        let mut app = app_with_preview_doc(&active, markdown);
        let mut initial_state = None;
        /* WHY: Run first frame to establish initial state */
        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                initial_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_h_right"),
                ));
            });
        });
        let initial_width = initial_state
            .expect("preview panel rect after first frame")
            .outer_rect
            .width();
        println!("frame 0: width={initial_width}");
        /* WHY: Run 9 more frames - width must remain stable (no ratchet). */
        for frame_idx in 1..=9 {
            let mut current_state = None;
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let egui_ctx = ui.ctx().clone();

                    crate::views::layout::split::HorizontalSplit::new(

                        &egui_ctx,
                        &mut app,
                        PaneOrder::EditorFirst,
                    ).show(ui);
                    current_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                        PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_h_right"),
                    ));
                });
            });
            let current_width = current_state
            .expect("preview panel rect")
            .outer_rect
            .width();

            println!("frame {frame_idx}: width={current_width} (delta={})", current_width - initial_width);
            assert!(
                (current_width - initial_width).abs() <= 20.0,
                "Ratchet Bug: preview panel width drifted on frame {frame_idx}. \
                 initial={initial_width}, current={current_width}",
            );
        }
    }

    #[test]
    fn horizontal_split_width_shrinks_after_resize_with_table_content() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/table_resize.md");
        let markdown = concat!(
            "# Table Resize\n\n",
            "| Feature | Status | Notes |\n",
            "|---------|--------|-------|\n",
            "| Markdown | OK | Full support |\n",
            "| Mermaid | OK | Uses local Mermaid.js |\n",
            "| PlantUML | OK | Requires jar |\n",
            "| Drawio | OK | Pure Rust |\n\n",
            "## Tail\n\n",
            "Body text that should never force the preview panel wider than the split container.\n"
        );
        let mut app = app_with_preview_doc(&active, markdown);
        let mut wide_state = None;

        for _ in 0..3 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let egui_ctx = ui.ctx().clone();

                    crate::views::layout::split::HorizontalSplit::new(

                        &egui_ctx,
                        &mut app,
                        PaneOrder::EditorFirst,
                    )
                    .show(ui);
                    wide_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                        PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_h_right"),
                    ));
                });
            });
        }

        let wide_rect = wide_state
        .expect("preview panel rect after wide frame")
        .outer_rect;

        let mut narrow_state = None;
        for _ in 0..3 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let egui_ctx = ui.ctx().clone();
                    let panel_id = PreviewLogicOps::preview_panel_id(
                        Some(active.as_path()),
                        "preview_panel_h_right",
                    );
                    ui.ctx().data_mut(|data| {
                        data.insert_persisted(
                            ui.scope_id().with(panel_id),
                            egui::containers::panel::PanelState {
                                outer_rect: Rect::from_min_size(
                                    pos2(0.0, 0.0),
                                    egui::vec2(300.0, 800.0),
                                ),
                            },
                        );
                    });

                    crate::views::layout::split::HorizontalSplit::new(

                        &egui_ctx,
                        &mut app,
                        PaneOrder::EditorFirst,
                    )
                    .show(ui);
                    narrow_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                        PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_h_right"),
                    ));
                });
            });
        }

        let narrow_rect = narrow_state
        .expect("preview panel rect after forced narrow frame")
        .outer_rect;

        assert!(
            narrow_rect.width() < wide_rect.width() - 200.0,
            "horizontal split must honor a manually shrunken panel state, wide={} narrow={}",
            wide_rect.width(),
            narrow_rect.width()
        );
        assert!(
            narrow_rect.width() <= 400.0,
            "narrow preview should remain compact after a forced shrink, got {}",
            narrow_rect.width()
        );
    }

    #[test]
    fn new_vertical_split_starts_at_half_height_even_if_another_tab_has_panel_state() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/active.md");
        let stale = PathBuf::from("/tmp/stale.md");
        let mut app = app_with_preview_doc(&active, "Body");
        let mut preview_state = None;

        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();
                ui.ctx().data_mut(|data| {
                    data.insert_persisted(
                        ui.scope_id().with(PreviewLogicOps::preview_panel_id(
                            Some(stale.as_path()),
                            "preview_panel_v_bottom",
                        )),
                        PanelState {
                            outer_rect: Rect::from_min_size(
                                pos2(0.0, 0.0),
                                egui::vec2(1200.0, 180.0),
                            ),
                        },
                    );
                });

                crate::views::layout::split::VerticalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                preview_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_v_bottom"),
                ));
            });
        });

        let preview_rect = preview_state
        .expect("preview panel rect")
        .outer_rect;
        assert!(
            preview_rect.height() >= 50.0 && preview_rect.height() <= 500.0,
            "fresh vertical split must ignore stale panel state and stay in a sane range, got {}",
            preview_rect.height()
        );
    }

    #[test]
    fn split_preview_wraps_long_lines_without_horizontal_overflow() {
        let ctx = test_context();
        let path = PathBuf::from("/tmp/long-line.md");
        let long_line = "\u{3042}".repeat(240);
        let mut app = app_with_preview_doc(&path, &long_line);
        let mut preview_state = None;

        let output = ctx.run_ui(test_input(egui::vec2(900.0, 700.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                preview_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(path.as_path()), "preview_panel_h_right"),
                ));
            });
        });

        let preview_rect = preview_state
        .expect("preview panel rect")
        .outer_rect;
        let shapes = flatten_shapes(output.shapes.iter());
        let text_shape = shapes
            .iter()
            .find_map(|shape| match shape {
                egui::epaint::Shape::Text(text)
                    if text.galley.job.text.contains(&long_line[..60]) =>
                {
                    Some(text)
                }
                _ => None,
            })
            .expect("long preview text shape");

        assert!(
            text_shape.galley.rows.len() > 1,
            "long preview line must wrap instead of staying on a single row"
        );
        assert!(
            text_shape.visual_bounding_rect().right()
                <= preview_rect.right() - PREVIEW_CONTENT_PADDING + 4.0,
            "wrapped preview text must stay within the preview panel"
        );
    }

    #[test]
    fn inline_code_uses_configured_background_in_preview() {
        let ctx = test_context();
        let code_background = crate::theme_bridge::WHITE;
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            ctx.style_mut_of(theme, |style| {
                style.visuals.code.bg_color = code_background;
                style.visuals.faint_bg_color = crate::theme_bridge::BLACK;
            });
        }
        let path = PathBuf::from("/tmp/inline-code-background.md");
        let mut app = app_with_preview_doc(&path, "normal `code-background-marker` text");
        let output = ctx.run_ui(test_input(egui::vec2(900.0, 700.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();
                crate::views::layout::split::HorizontalSplit::new(
                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                )
                .show(ui);
            });
        });
        let shapes = flatten_shapes(output.shapes.iter());
        let code = shapes.iter().find_map(|shape| match shape {
            egui::epaint::Shape::Text(text) => text.galley.job.sections.iter().find(|section| {
                text.galley.job.text[section.byte_range.start.0..section.byte_range.end.0]
                    .contains("code-background-marker")
            }),
            _ => None,
        });
        assert_eq!(code.expect("inline code text").format.background, code_background);
    }

    #[test]
    fn split_preview_wraps_long_inline_code_without_horizontal_overflow() {
        let ctx = test_context();
        let path = PathBuf::from("/tmp/long-inline-code.md");
        let inline_code = format!("`{}`", "\u{3042}".repeat(240));
        let mut app = app_with_preview_doc(&path, &inline_code);
        let mut preview_state = None;

        let output = ctx.run_ui(test_input(egui::vec2(900.0, 700.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                preview_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(path.as_path()), "preview_panel_h_right"),
                ));
            });
        });

        let preview_rect = preview_state
        .expect("preview panel rect")
        .outer_rect;
        let shapes = flatten_shapes(output.shapes.iter());
        let text_shape = shapes
            .iter()
            .find_map(|shape| match shape {
                egui::epaint::Shape::Text(text)
                    if text.galley.job.text.contains(&"\u{3042}".repeat(60)) =>
                {
                    Some(text)
                }
                _ => None,
            })
            .expect("long inline code text shape");

        assert!(
            text_shape.galley.rows.len() > 1,
            "long inline code must wrap instead of staying on a single row"
        );
        assert!(
            text_shape.visual_bounding_rect().right()
                <= preview_rect.right() - PREVIEW_CONTENT_PADDING + 4.0,
            "wrapped inline code must stay within the preview panel"
        );
    }

    #[test]
    fn split_preview_wraps_long_markdown_with_mixed_inline_styles() {
        let ctx = test_context();
        let path = PathBuf::from("/tmp/blockquote-strong.md");
        let markdown = concat!(
            "> **Note:** On macOS Sequoia (15.x), Gatekeeper requires this command for apps not notarized with Apple. ",
            "Alternatively, go to System Settings -> Privacy & Security -> \"Open Anyway\" after the first launch attempt.\n"
        );
        let mut app = app_with_preview_doc(&path, markdown);
        let mut preview_state = None;

        let output = ctx.run_ui(test_input(egui::vec2(900.0, 700.0)), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                preview_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(path.as_path()), "preview_panel_h_right"),
                ));
            });
        });

        let preview_rect = preview_state
        .expect("preview panel rect")
        .outer_rect;
        let shapes = flatten_shapes(output.shapes.iter());
        let text_shapes: Vec<&egui::epaint::TextShape> = shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::epaint::Shape::Text(text)
                    if text.galley.job.text.contains("Note:")
                        || text.galley.job.text.contains("Gatekeeper requires") =>
                {
                    Some(text)
                }
                _ => None,
            })
            .collect();

        assert!(
            !text_shapes.is_empty(),
            "expected mixed-style blockquote text shapes"
        );

        let max_right = text_shapes
            .iter()
            .map(|text| text.visual_bounding_rect().right())
            .fold(f32::NEG_INFINITY, f32::max);
        let max_rows = text_shapes
            .iter()
            .map(|text| text.galley.rows.len())
            .max()
            .unwrap_or(0);

        assert!(
            max_rows > 1,
            "mixed-style blockquote must wrap to multiple rows"
        );
        assert!(
            max_right <= preview_rect.right() - PREVIEW_CONTENT_PADDING + 4.0,
            "mixed-style blockquote must stay within preview width, got right edge {max_right}"
        );
    }


    #[test]
    fn vertical_split_editor_has_sufficient_height_for_scrolling() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/vsplit_scroll.md");
        let long_content = (0..100).map(|i| format!("Line {i}\n")).collect::<String>();
        let mut app = app_with_preview_doc(&active, &long_content);
        let total_height = 800.0_f32;
        let mut preview_state = None;

        for _ in 0..3 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, total_height)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::VerticalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
                preview_state = PanelState::load(ui.ctx(), ui.scope_id().with(
                    PreviewLogicOps::preview_panel_id(Some(active.as_path()), "preview_panel_v_bottom"),
                ));
            });
            });
        }

        let preview_rect = preview_state
        .expect("preview panel rect")
        .outer_rect;

        let editor_height = total_height - preview_rect.height();
        let min_editor_ratio = 0.30;

        assert!(
            editor_height >= total_height * min_editor_ratio,
            "Editor panel in vertical split must have at least {:.0}% of total height for scrolling. \
             Got editor_height={editor_height:.1}, preview_height={:.1}, total={total_height:.1}",
            min_editor_ratio * 100.0,
            preview_rect.height(),
        );
    }


    #[test]
    fn vertical_split_editor_to_preview_scroll_sync() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/vsplit_sync_e2p.md");
        let long_content = (0..100).map(|i| format!("Line {i}\n")).collect::<String>();
        let mut app = app_with_preview_doc(&active, &long_content);

        for _ in 0..5 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::VerticalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
            });
            });
        }

        app.state.scroll.logical_position.progress = 0.5;
        app.state.scroll.source = ScrollSource::Editor;

        for _ in 0..3 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::VerticalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
            });
            });
        }

        assert_eq!(
            app.state.scroll.source,
            ScrollSource::Neither,
            "Editor→Preview sync must settle to Neither after consumption. \
             Got {:?}, fraction={:.4}",
            app.state.scroll.source,
            app.state.scroll.logical_position.progress,
        );
    }

    #[test]
    fn horizontal_split_editor_to_preview_scroll_sync() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/hsplit_sync_e2p.md");
        let long_content = (0..100).map(|i| format!("Line {i}\n")).collect::<String>();
        let mut app = app_with_preview_doc(&active, &long_content);

        for _ in 0..5 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
            });
            });
        }

        app.state.scroll.logical_position.progress = 0.5;
        app.state.scroll.source = ScrollSource::Editor;

        for _ in 0..3 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::HorizontalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
            });
            });
        }

        assert_eq!(
            app.state.scroll.source,
            ScrollSource::Neither,
            "Editor→Preview sync must settle to Neither in horizontal split. \
             Got {:?}, fraction={:.4}",
            app.state.scroll.source,
            app.state.scroll.logical_position.progress,
        );
    }

    #[test]
    fn vertical_split_editor_to_preview_scroll_sync_after_swap() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/vsplit_sync_swap.md");
        let long_content = (0..100).map(|i| format!("Line {i}\n")).collect::<String>();
        let mut app = app_with_preview_doc(&active, &long_content);

        for _ in 0..5 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::VerticalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::PreviewFirst,
                ).show(ui);
            });
            });
        }

        app.state.scroll.logical_position.progress = 0.5;
        app.state.scroll.source = ScrollSource::Editor;

        for _ in 0..3 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::VerticalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::PreviewFirst,
                ).show(ui);
            });
            });
        }

        assert_eq!(
            app.state.scroll.source,
            ScrollSource::Neither,
            "Editor→Preview sync must settle to Neither after order swap. \
             Got {:?}, fraction={:.4}",
            app.state.scroll.source,
            app.state.scroll.logical_position.progress,
        );
    }

    #[test]
    fn vertical_split_preview_to_editor_scroll_sync() {
        let ctx = test_context();
        let active = PathBuf::from("/tmp/vsplit_sync_p2e.md");
        let long_content = (0..100).map(|i| format!("Line {i}\n")).collect::<String>();
        let mut app = app_with_preview_doc(&active, &long_content);

        for _ in 0..5 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::VerticalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
            });
            });
        }

        app.state.scroll.logical_position.progress = 0.5;
        app.state.scroll.source = ScrollSource::Preview;

        for _ in 0..3 {
            let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                let egui_ctx = ui.ctx().clone();

                crate::views::layout::split::VerticalSplit::new(

                    &egui_ctx,
                    &mut app,
                    PaneOrder::EditorFirst,
                ).show(ui);
            });
            });
        }

        assert_eq!(
            app.state.scroll.source,
            ScrollSource::Neither,
            "Preview→Editor sync must settle to Neither in vertical split. \
             Got {:?}, fraction={:.4}",
            app.state.scroll.source,
            app.state.scroll.logical_position.progress,
        );
    }

    #[test]
    fn refresh_diagrams_update_clears_image_caches() {
        let ctx = test_context();
        let mut frame = eframe::Frame::_new_kittest();
        let path = PathBuf::from("/tmp/refresh-cache.md");
        let mut app = app_with_preview_doc(&path, "# Refresh cache");
        let forget_all_calls = Arc::new(AtomicUsize::new(0));

        ctx.add_bytes_loader(Arc::new(CountingBytesLoader {
            forget_all_calls: Arc::clone(&forget_all_calls),
        }));
        app.pending_action = AppAction::RefreshDiagrams;

        let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ui| {
            app.ui(ui, &mut frame);
        });

        assert!(
            forget_all_calls.load(Ordering::SeqCst) >= 1,
            "RefreshDiagrams must clear image caches before rerendering preview"
        );
    }
}
