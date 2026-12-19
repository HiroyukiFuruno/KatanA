use super::shortcut_keys::ShortcutKeyOps;
use crate::shell::KatanaApp;
use crate::state::command_inventory::{CommandInventory, CommandInventoryItem};
use crate::state::shortcut_context::{ShortcutContext, ShortcutContextResolver};
use eframe::egui;

impl KatanaApp {
    pub(super) fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        self.refresh_document_operation_runtime();
        let active_context = ShortcutContextResolver::resolve(&self.state, ctx);

        /* WHY: During shortcut recording the user is intentionally pressing
        keys to assign them. We must not intercept those inputs as commands. */
        if active_context == ShortcutContext::Recording {
            return;
        }

        let bindings = self
            .state
            .config
            .settings
            .settings()
            .shortcuts
            .current_os_bindings();
        for cmd in prioritized_commands(bindings) {
            if !ShortcutContextResolver::context_allows(cmd.context, active_context)
                || !(cmd.is_available)(&self.state)
            {
                continue;
            }
            if shortcuts(&cmd, bindings)
                .any(|raw| command_shortcut_consumed(ctx, active_context, raw))
            {
                self.pending_action = cmd.action;
                break;
            }
        }
    }
}
type Bindings = std::collections::HashMap<String, String>;
fn shortcuts<'a>(
    cmd: &'a CommandInventoryItem,
    bindings: &'a Bindings,
) -> impl Iterator<Item = &'a str> {
    let custom = bindings.get(cmd.id);
    custom.into_iter().map(String::as_str).chain(
        cmd.default_shortcuts
            .iter()
            .copied()
            .filter(move |_| custom.is_none()),
    )
}
fn prioritized_commands(bindings: &Bindings) -> Vec<CommandInventoryItem> {
    /* WHY: 修飾キーの多い候補を先に判定し、部分一致による誤発火を避ける。 */
    let mut commands = CommandInventory::all();
    commands.sort_by_cached_key(|cmd| {
        std::cmp::Reverse(
            shortcuts(cmd, bindings)
                .map(|s| s.split('+').count())
                .max()
                .unwrap_or(0),
        )
    });
    commands
}
fn command_shortcut_consumed(
    ctx: &egui::Context,
    active_context: ShortcutContext,
    raw_shortcut: &str,
) -> bool {
    let Some(parsed) = ShortcutKeyOps::parse_shortcut(raw_shortcut) else {
        return false;
    };
    if active_context == ShortcutContext::Editor && ShortcutKeyOps::editor_keeps_shortcut(&parsed) {
        return false;
    }
    ctx.input_mut(|i| i.consume_shortcut(&parsed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_state::{AppAction, AppState};
    use crate::editor_undo::EditorUndoIdentity;
    use katana_core::{ai::AiProviderRegistry, document::Document, plugin::PluginRegistry};
    use std::path::Path;
    use std::sync::Arc;

    fn app_with_focused_editor(ctx: &egui::Context) -> KatanaApp {
        let mut state = AppState::new(
            AiProviderRegistry::new(),
            PluginRegistry::new(),
            Default::default(),
            Arc::new(katana_platform::InMemoryCacheService::default()),
        );
        state
            .document
            .open_documents
            .push(Document::new("/tmp/editor.md", ""));
        state.document.active_doc_idx = Some(0);

        let editor_id = EditorUndoIdentity::text_edit_id(None, Path::new("/tmp/editor.md"));
        ctx.memory_mut(|mem| {
            mem.request_focus(editor_id);
        });

        KatanaApp::new(state)
    }

    fn shifted_primary_v_input() -> egui::RawInput {
        let mut modifiers = egui::Modifiers::NONE;
        modifiers.command = true;
        modifiers.shift = true;
        let mut input = egui::RawInput::default();
        input.events.push(egui::Event::Key {
            key: egui::Key::V,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        });
        input
    }

    #[test]
    fn handle_shortcuts_queues_clipboard_image_for_shifted_primary_v_in_editor() {
        let ctx = egui::Context::default();
        let mut app = app_with_focused_editor(&ctx);

        crate::test_ui::TestUiOps::run(&ctx, shifted_primary_v_input(), |ctx| {
            app.handle_shortcuts(ctx);
        });

        assert!(matches!(
            app.pending_action,
            AppAction::IngestClipboardImage
        ));
    }
}
