use super::frame_progress::step_for_seconds;
use super::*;

pub(super) fn run_command_palette(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    query: &str,
    katana_mode: bool,
    execute_first: bool,
    keystroke_delay_seconds: f64,
    pause_after_seconds: f64,
) -> Result<()> {
    let open_action = if katana_mode {
        AppAction::ToggleKatanaCommandPalette
    } else {
        AppAction::ToggleCommandPalette
    };
    harness.state_mut().trigger_action(open_action);
    step_for_seconds(harness, recording.as_deref_mut(), 0.25)?;

    /* WHY: 本体と同じ入力経路で検索し、文書別制御を撮影側へ重複実装しない。 */
    for ch in query.chars() {
        harness
            .input_mut()
            .events
            .push(egui::Event::Text(ch.to_string()));
        step_for_seconds(harness, recording.as_deref_mut(), keystroke_delay_seconds)?;
    }

    step_for_seconds(harness, recording.as_deref_mut(), pause_after_seconds)?;

    if execute_first {
        let first = harness
            .state_mut()
            .app_state_mut()
            .command_palette
            .results
            .first()
            .cloned()
            .context("command palette had no matching result")?;
        execute_palette_result(harness, &first);
        {
            let app = harness.state_mut().app_state_mut();
            app.command_palette.is_open = false;
        }
        step_for_seconds(harness, recording, 0.45)?;
    }

    Ok(())
}

fn execute_palette_result(harness: &mut Harness<'_, KatanaApp>, result: &CommandPaletteResult) {
    let app_action = match &result.execute_payload {
        CommandPaletteExecutePayload::DispatchAppAction(action) => action.clone(),
        CommandPaletteExecutePayload::OpenFile(path) => AppAction::SelectDocument(path.clone()),
        CommandPaletteExecutePayload::NavigateToContent {
            path,
            line,
            byte_range,
        } => AppAction::SelectDocumentAndJump {
            path: path.clone(),
            line: *line,
            byte_range: byte_range.clone(),
        },
    };
    harness.state_mut().trigger_action(app_action);
}
