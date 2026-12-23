use super::video::maybe_capture_recording_frame;
use super::workspace::parse_settings_tab;
use super::*;

impl Execution<'_> {
    pub(super) fn settings(&mut self, action: &UiAction) -> Result<bool> {
        match action {
            UiAction::OpenSettingsTab { tab } => {
                if !self
                    .harness
                    .state_mut()
                    .app_state_mut()
                    .layout
                    .show_settings
                {
                    self.harness
                        .state_mut()
                        .trigger_action(AppAction::ToggleSettings);
                }
                for _ in 0..30 {
                    self.harness.step();
                    maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
                }
                let (settings_tab, settings_section) = parse_settings_tab(tab);
                let config = &mut self.harness.state_mut().app_state_mut().config;
                config.active_settings_tab = settings_tab;
                config.active_settings_section = settings_section;
                let fps = self.recording.as_ref().map(|r| r.fps).unwrap_or(60);
                for _ in 0..fps {
                    self.harness.step();
                    maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
                }
            }
            UiAction::ForceOpenAccordion { id } => {
                let egui_id = egui::Id::unique(id.as_str());
                let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                    &self.harness.ctx,
                    egui_id,
                    false,
                );
                state.set_open(true);
                state.store(&self.harness.ctx);
                let fps = self.recording.as_ref().map(|r| r.fps).unwrap_or(60);
                for _ in 0..fps {
                    self.harness.step();
                    maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
                }
            }
            UiAction::OpenIconsAdvancedPanel => {
                self.harness.ctx.data_mut(|d| {
                    d.insert_temp(egui::Id::unique("icons_advanced_is_open"), true);
                });
                let fps = self.recording.as_ref().map(|r| r.fps).unwrap_or(60);
                for _ in 0..fps {
                    self.harness.step();
                    maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
                }
            }
            UiAction::ScrollDown { amount } => {
                // Move pointer to center of settings content area, then scroll
                let viewport = self.harness.ctx.viewport_rect();
                let pos = egui::pos2(viewport.center().x, viewport.center().y);
                self.harness
                    .input_mut()
                    .events
                    .push(egui::Event::PointerMoved(pos));
                self.harness
                    .input_mut()
                    .events
                    .push(egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::Vec2::new(0.0, *amount),
                        modifiers: egui::Modifiers::NONE,
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                    });
                let fps = self.recording.as_ref().map(|r| r.fps).unwrap_or(60);
                for _ in 0..fps {
                    self.harness.step();
                    maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
                }
            }
            UiAction::SetScrollOffset { id: _, y } => {
                // Send wheel events in batches to reach the target offset.
                // Each batch moves the pointer to center and scrolls negatively
                // (positive y = scroll up in egui's convention).
                const BATCH: f32 = 200.0;
                let mut remaining = *y;
                while remaining > 0.0 {
                    let delta = remaining.min(BATCH);
                    remaining -= delta;
                    let viewport = self.harness.ctx.viewport_rect();
                    let pos = egui::pos2(viewport.center().x, viewport.center().y);
                    self.harness
                        .input_mut()
                        .events
                        .push(egui::Event::PointerMoved(pos));
                    self.harness
                        .input_mut()
                        .events
                        .push(egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::Vec2::new(0.0, -delta),
                            modifiers: egui::Modifiers::NONE,
                            phase: egui::TouchPhase::Move,
                            source: egui::MouseWheelSource::Unknown,
                        });
                    for _ in 0..30 {
                        self.harness.step();
                        maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
                    }
                }
            }
            UiAction::OpenFirstChangelogSection => {
                // Changelog accordion IDs are the version strings.
                // The first (top) section matches the current app version.
                let version = katana_ui::about_info::APP_VERSION;
                let egui_id = egui::Id::unique(version);
                let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
                    &self.harness.ctx,
                    egui_id,
                    false,
                );
                state.set_open(true);
                state.store(&self.harness.ctx);
                let fps = self.recording.as_ref().map(|r| r.fps).unwrap_or(60);
                for _ in 0..fps {
                    self.harness.step();
                    maybe_capture_recording_frame(&mut self.harness, self.recording.as_mut())?;
                }
            }
            _ => bail!("invalid action for settings"),
        }
        Ok(true)
    }
}
