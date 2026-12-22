use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use katana_ui::app_state::{AppAction, ViewMode};

use crate::integration::harness_utils::{fresh_temp_dir, setup_harness, wait_for_workspace_load};

fn click_code_editor_input(
    harness: &mut egui_kittest::Harness<'static, katana_ui::shell::KatanaApp>,
) {
    for attempt in 0..600 {
        if let Some(editor) = harness.query_by(|node| {
            node.role() == Role::MultilineTextInput
                && node
                    .value()
                    .as_deref()
                    .is_some_and(|value| value.contains("alpha"))
        }) {
            editor.click();
            harness.step();
            return;
        }

        if let Some(editor) = harness.query_by(|node| node.role() == Role::MultilineTextInput) {
            editor.click();
            harness.step();
            return;
        }

        harness.step();

        if attempt < 20 {
            std::thread::yield_now();
        } else {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    panic!("code editor input with expected text did not appear in time");
}

fn open_code_only_document(
    harness: &mut egui_kittest::Harness<'static, katana_ui::shell::KatanaApp>,
    prefix: &str,
    filename: &str,
    content: &str,
) {
    let temp_dir = fresh_temp_dir(prefix);
    let test_file = temp_dir.join(filename);
    std::fs::write(&test_file, content).unwrap();

    harness
        .state_mut()
        .trigger_action(AppAction::OpenWorkspace(temp_dir));
    wait_for_workspace_load(harness);
    harness
        .state_mut()
        .trigger_action(AppAction::SelectDocument(test_file.canonicalize().unwrap()));
    harness.run_steps(10);

    harness
        .state_mut()
        .app_state_mut()
        .set_active_view_mode(ViewMode::CodeOnly);
    harness.run_steps(5);
}

#[path = "editor_view_state.rs"]
mod editor_view_state;

#[path = "code_block_menu.rs"]
mod code_block_menu;

#[path = "clipboard_images.rs"]
mod clipboard_images;
