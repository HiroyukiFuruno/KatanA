use super::browser_frames::current_html_browser_frame_generation;
use super::browser_frames::wait_for_html_browser_frame_advance_and_idle;
use super::*;

pub(super) fn click_at<State>(
    harness: &mut Harness<'_, State>,
    pos: egui::Pos2,
    button: ClickButton,
) {
    move_pointer(harness, pos);
    send_pointer_button_state(harness, pos, button, true);
    send_pointer_button_state(harness, pos, button, false);
}

pub(super) fn move_pointer<State>(harness: &mut Harness<'_, State>, pos: egui::Pos2) {
    harness
        .input_mut()
        .events
        .push(egui::Event::PointerMoved(pos));
    harness.step();
}

pub(super) fn send_pointer_button_state<State>(
    harness: &mut Harness<'_, State>,
    pos: egui::Pos2,
    button: ClickButton,
    pressed: bool,
) {
    let pointer_button = match button {
        ClickButton::Primary => egui::PointerButton::Primary,
        ClickButton::Secondary => egui::PointerButton::Secondary,
    };
    harness.input_mut().events.push(egui::Event::PointerButton {
        pos,
        button: pointer_button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    });
    harness.step();
}

pub(super) fn screenshot_key(key: &str) -> Result<egui::Key> {
    match key.trim().to_ascii_lowercase().as_str() {
        "arrowdown" | "down" => Ok(egui::Key::ArrowDown),
        "arrowleft" | "left" => Ok(egui::Key::ArrowLeft),
        "arrowright" | "right" => Ok(egui::Key::ArrowRight),
        "arrowup" | "up" => Ok(egui::Key::ArrowUp),
        "end" => Ok(egui::Key::End),
        "enter" => Ok(egui::Key::Enter),
        "escape" | "esc" => Ok(egui::Key::Escape),
        "home" => Ok(egui::Key::Home),
        "space" => Ok(egui::Key::Space),
        value => anyhow::bail!("unsupported screenshot key {value:?}"),
    }
}

pub(super) fn press_key(harness: &mut Harness<'_, KatanaApp>, key: egui::Key) {
    for pressed in [true, false] {
        send_key_state(harness, key, pressed);
    }
}

fn send_key_state(harness: &mut Harness<'_, KatanaApp>, key: egui::Key, pressed: bool) {
    harness.input_mut().events.push(egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    harness.step();
}

pub(super) fn press_key_and_wait_for_html_frames(
    harness: &mut Harness<'_, KatanaApp>,
    recording: Option<&mut ActiveRecording>,
    key: egui::Key,
    timeout_seconds: f64,
) -> Result<()> {
    let previous_generation = harness
        .state_mut()
        .html_browser_frame_generation_for_test()
        .context("wait_for_html_frame requires an active HTML browser frame")?;
    send_key_state(harness, key, true);
    send_key_state(harness, key, false);
    wait_for_html_browser_frame_advance_and_idle(
        harness,
        recording,
        previous_generation,
        timeout_seconds,
    )
}

pub(super) fn dispatch_html_input_burst_and_wait(
    harness: &mut Harness<'_, KatanaApp>,
    recording: Option<&mut ActiveRecording>,
    count: u32,
    timeout_seconds: f64,
) -> Result<()> {
    ensure!(count > 0, "HTML browser input burst count must be positive");
    let previous_generation = current_html_browser_frame_generation(harness)?;
    harness
        .state_mut()
        .dispatch_html_browser_input_burst_for_test(count)
        .map_err(anyhow::Error::msg)?;
    wait_for_html_browser_frame_advance_and_idle(
        harness,
        recording,
        previous_generation,
        timeout_seconds,
    )
}
