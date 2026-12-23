use super::frame_progress::step_for_seconds;
use super::input::click_at;
use super::*;

pub(super) fn select_theme_preset_in_settings(
    harness: &mut Harness<'_, KatanaApp>,
    recording: Option<&mut ActiveRecording>,
    preset: &str,
) -> Result<()> {
    {
        let app = harness.state_mut().app_state_mut();
        if !app.layout.show_settings {
            bail!("theme preset selection requires settings window to be open");
        }
        if app.config.active_settings_tab != SettingsTab::Theme {
            bail!("theme preset selection requires Settings > Theme to be active");
        }
    }
    let theme_preset = match preset {
        "katana_dark" => ThemePreset::KatanaDark,
        "katana_light" => ThemePreset::KatanaLight,
        other => bail!("unsupported theme preset for demo: {other}"),
    };
    {
        let app = harness.state_mut().app_state_mut();
        let settings = app.config.settings.settings_mut();
        settings.theme.preset = theme_preset;
        settings.theme.theme = match theme_preset.colors().mode {
            ThemeMode::Dark => "dark".to_string(),
            ThemeMode::Light => "light".to_string(),
        };
        settings.theme.active_custom_theme = None;
        settings.theme.custom_color_overrides = None;
        let _ = app.config.try_save_settings();
    }
    step_for_seconds(harness, recording, 1.2)
}

pub(super) fn navigate_slideshow(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    direction: &str,
    steps: u32,
    wait_seconds: f64,
) -> Result<()> {
    let delta: i32 = match direction {
        "next" | "right" => 1,
        "prev" | "left" => -1,
        other => bail!("unsupported slideshow direction: {other}"),
    };
    for _ in 0..steps {
        let layout = &mut harness.state_mut().app_state_mut().layout;
        if delta > 0 {
            layout.slideshow_page += 1;
        } else {
            layout.slideshow_page = layout.slideshow_page.saturating_sub(1);
        }
        step_for_seconds(harness, recording.as_deref_mut(), wait_seconds)?;
    }
    Ok(())
}

pub(super) fn assert_node_bounds(
    rect: egui::Rect,
    viewport: egui::Rect,
    bounds: [f32; 4],
) -> Result<()> {
    ensure!(
        bounds.iter().all(|value| value.is_finite()),
        "node bounds must be finite"
    );
    let region = egui::Rect::from_min_max(
        egui::pos2(bounds[0], bounds[1]),
        egui::pos2(bounds[2], bounds[3]),
    );
    ensure!(
        region.is_positive() && viewport.contains_rect(region),
        "expected node region must be positive and inside viewport: {region:?}"
    );
    ensure!(
        rect.is_finite() && rect.is_positive() && region.contains_rect(rect),
        "node escaped expected region: rect={rect:?}, region={region:?}"
    );
    println!("  node bounds verified: {rect:?} inside {region:?}");
    Ok(())
}

pub(super) fn click_node<State>(
    harness: &mut Harness<'_, State>,
    label: &str,
    button: ClickButton,
) {
    let viewport = harness.ctx.viewport_rect();
    let all_rects: Vec<_> = harness
        .get_all_by_label(label)
        .map(|node| node.rect())
        .collect();
    let visible_rects: Vec<_> = all_rects
        .iter()
        .copied()
        .filter(|rect| viewport.intersects(*rect))
        .collect();
    let [logical_rect] = visible_rects.as_slice() else {
        panic!(
            "expected exactly one visible accessibility node {label:?}, found {}: {visible_rects:?}; all: {all_rects:?}",
            visible_rects.len()
        );
    };
    // Node::rect uses logical coordinates, so reapplying the scale would shift the click target.
    let logical_pos = logical_rect.center();
    println!("  click accessibility node {label:?}: {logical_rect:?} -> {logical_pos:?}");
    click_at(harness, logical_pos, button);
}
