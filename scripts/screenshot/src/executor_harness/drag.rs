use super::frame_progress::step_for_seconds;
use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn perform_drag_by_labels(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    from_label: &str,
    to_label: &str,
    move_steps: u32,
    hold_seconds: f64,
    wait_seconds: f64,
) -> Result<()> {
    let move_steps = move_steps.max(1);

    let from_node = harness.get_by_label(from_label);
    let to_node = harness.get_by_label(to_label);
    let from_pos = from_node.rect().center();
    let to_pos = to_node.rect().center();

    harness
        .input_mut()
        .events
        .push(egui::Event::PointerMoved(from_pos));
    harness.step();
    maybe_capture_recording_frame(harness, recording.as_deref_mut())?;

    if hold_seconds > 0.0 {
        step_for_seconds(harness, recording.as_deref_mut(), hold_seconds)?;
    }

    harness.input_mut().events.push(egui::Event::PointerButton {
        pos: from_pos,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    harness.step();
    maybe_capture_recording_frame(harness, recording.as_deref_mut())?;

    for i in 1..=move_steps {
        let t = (i as f32) / (move_steps as f32);
        let current = egui::pos2(
            from_pos.x + (to_pos.x - from_pos.x) * t,
            from_pos.y + (to_pos.y - from_pos.y) * t,
        );
        harness
            .input_mut()
            .events
            .push(egui::Event::PointerMoved(current));
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        sleep_frame(60.0);
    }

    harness.input_mut().events.push(egui::Event::PointerButton {
        pos: to_pos,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    harness.step();
    maybe_capture_recording_frame(harness, recording.as_deref_mut())?;

    step_for_seconds(harness, recording, wait_seconds)?;
    Ok(())
}
