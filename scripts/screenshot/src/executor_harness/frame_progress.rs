use super::video::maybe_capture_recording_frame;
use super::workspace::sleep_frame;
use super::*;

pub(super) fn step_for_seconds(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    seconds: f64,
) -> Result<()> {
    let fps = recording.as_ref().map(|r| r.fps as f64).unwrap_or(60.0);
    let frames = ((seconds * fps) as usize).max(1);
    for _ in 0..frames {
        harness.step();
        maybe_capture_recording_frame(harness, recording.as_deref_mut())?;
        sleep_frame(fps);
    }
    Ok(())
}

pub(super) fn step_opens_document(step: &Step) -> bool {
    match step {
        Step::OpenFile(_) => true,
        Step::Action(action) => matches!(
            &action.action,
            UiAction::OpenUrl { .. }
                | UiAction::OpenFixtureUrl { .. }
                | UiAction::OpenFixtureDocumentUrl { .. }
                | UiAction::OpenFixtureDocumentErrorUrl { .. }
        ),
        _ => false,
    }
}

pub(super) fn html_browser_frame_identity(
    harness: &mut Harness<'_, KatanaApp>,
) -> Option<HtmlBrowserFrameIdentity> {
    let app = harness.state_mut();
    Some(HtmlBrowserFrameIdentity {
        document_path: app.app_state_for_test().active_path()?,
        origin: app.html_browser_origin_for_test()?,
        generation: app.html_browser_frame_generation_for_test()?,
    })
}

pub(super) fn document_frame_identity(
    harness: &mut Harness<'_, KatanaApp>,
) -> Option<DocumentFrameIdentity> {
    let (document_path, format, active_index, item_count, node_kind) =
        harness.state_mut().document_frame_for_test()?;
    Some(DocumentFrameIdentity {
        document_path,
        format,
        active_index,
        item_count,
        node_kind,
    })
}
