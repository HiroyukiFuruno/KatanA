use super::browser_assertions::async_assert_deadline;
use super::input::move_pointer;
use super::input::send_pointer_button_state;
use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn html_browser_frame_advanced(
    previous: Option<&HtmlBrowserFrameIdentity>,
    current: Option<&HtmlBrowserFrameIdentity>,
) -> bool {
    current.is_some_and(|current| Some(current) != previous)
}

pub(super) fn document_failure_advanced(previous: Option<&str>, current: Option<&str>) -> bool {
    current.is_some_and(|current| Some(current) != previous)
}

pub(super) fn wait_for_html_browser_frame_advance_and_idle(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    previous_generation: u64,
    timeout_seconds: f64,
) -> Result<()> {
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        let generation = harness.state_mut().html_browser_frame_generation_for_test();
        let idle = harness.state_mut().html_browser_is_idle_for_test();
        if generation.is_some_and(|current| current > previous_generation) && idle == Some(true) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "HTML browser did not drain after generation {previous_generation} within {timeout_seconds:.2}s (latest generation: {generation:?}, adapter idle: {idle:?})"
            );
        }
        sleep_frame(60.0);
    }
}

fn wait_for_html_browser_idle(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    timeout_seconds: f64,
) -> Result<()> {
    let deadline = async_assert_deadline(timeout_seconds)?;
    loop {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        let idle = harness.state_mut().html_browser_is_idle_for_test();
        if idle == Some(true) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "HTML browser did not become idle within {timeout_seconds:.2}s (adapter idle: {idle:?})"
            );
        }
        sleep_frame(60.0);
    }
}

pub(super) fn click_at_and_wait_for_html_frame(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    position: egui::Pos2,
    button: ClickButton,
    timeout_seconds: f64,
) -> Result<()> {
    let display_rect = harness
        .state_mut()
        .html_browser_display_rect_for_test()
        .context("wait_for_html_frame requires an active HTML display rect")?;
    let staging_position = click_staging_position(display_rect, position);

    move_pointer(harness, staging_position);
    move_pointer(harness, position);
    wait_for_html_browser_idle(harness, recording.as_deref_mut(), timeout_seconds)?;
    let hover_generation = current_html_browser_frame_generation(harness)?;
    send_pointer_button_state(harness, position, button, true);
    send_pointer_button_state(harness, position, button, false);
    wait_for_html_browser_frame_advance_and_idle(
        harness,
        recording,
        hover_generation,
        timeout_seconds,
    )
}

pub(super) fn current_html_browser_frame_generation(
    harness: &mut Harness<'_, KatanaApp>,
) -> Result<u64> {
    harness
        .state_mut()
        .html_browser_frame_generation_for_test()
        .context("wait_for_html_frame requires an active HTML browser frame")
}

pub(super) fn click_staging_position(display_rect: egui::Rect, target: egui::Pos2) -> egui::Pos2 {
    let center = display_rect.center();
    let x = if target.x <= center.x {
        display_rect.right() - 1.0
    } else {
        display_rect.left() + 1.0
    };
    let y = if target.y <= center.y {
        display_rect.bottom() - 1.0
    } else {
        display_rect.top() + 1.0
    };
    egui::pos2(x, y)
}

pub(super) fn html_viewport_fraction_position(
    harness: &mut Harness<'_, KatanaApp>,
    x_fraction: f32,
    y_fraction: f32,
) -> Result<egui::Pos2> {
    ensure!(
        (0.0..=1.0).contains(&x_fraction) && (0.0..=1.0).contains(&y_fraction),
        "HTML viewport click fractions must be between 0 and 1"
    );
    let display_rect = harness
        .state_mut()
        .html_browser_display_rect_for_test()
        .context("HTML viewport click requires an active display rect")?;
    Ok(egui::pos2(
        display_rect.left() + display_rect.width() * x_fraction,
        display_rect.top() + display_rect.height() * y_fraction,
    ))
}
