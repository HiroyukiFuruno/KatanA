use crate::app_state::AppState;
use eframe::egui;

/// WHY: Defines the focus context in which a shortcut is valid.
/// This prevents context-unaware shortcut firing (e.g., primary+B firing
/// both Bold and Toggle Explorer simultaneously).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShortcutContext {
    /// Fires anywhere unless a more specific context is active.
    Global,
    /// Active only when the text editor pane has keyboard focus.
    Editor,
    /// Active only when the preview pane is the primary focus area.
    Preview,
    /// Active only when the sidebar explorer has focus (future use).
    Explorer,
    /// Active only when any modal overlay is open (command palette,
    /// search modal, file ops, etc.). Suppresses Global shortcuts.
    Modal,
    /// Active during shortcut key recording in settings.
    /// ALL other shortcuts are suppressed while this is active.
    Recording,
}

pub struct ShortcutContextResolver;

impl ShortcutContextResolver {
    /// WHY: Returns the highest-priority active context for the current
    /// frame. Priority: Recording > Modal > Editor > Preview > Explorer > Global.
    pub fn resolve(state: &AppState, ctx: &egui::Context) -> ShortcutContext {
        if Self::is_recording(ctx) {
            return ShortcutContext::Recording;
        }
        if Self::is_modal_active(state) {
            return ShortcutContext::Modal;
        }
        if Self::is_editor_focused(state, ctx) {
            return ShortcutContext::Editor;
        }
        if Self::is_preview_focused(state) {
            return ShortcutContext::Preview;
        }
        ShortcutContext::Global
    }

    /// WHY: Checks whether a shortcut recording session is in progress.
    /// The recording state is stored in egui temporary memory.
    pub fn is_recording(ctx: &egui::Context) -> bool {
        ctx.memory(|mem| {
            mem.data
                .get_temp::<String>(egui::Id::new("recording_shortcut_id"))
                .is_some_and(|s| !s.is_empty())
        })
    }

    /// WHY: Any modal-family overlay suppresses Global shortcuts to prevent
    /// accidental command firing while the user interacts with a modal.
    fn is_modal_active(state: &AppState) -> bool {
        state.command_palette.is_open
            || state.layout.show_search_modal
            || state.layout.create_fs_node_modal.is_some()
            || state.layout.rename_modal.is_some()
            || state.layout.delete_modal.is_some()
            || state.layout.pending_close_confirm.is_some()
            || state.layout.rename_tab_group_modal.is_some()
            || state.layout.group_draft.is_some()
    }

    /// WHY: Editor context is active when the text-edit widget within the
    /// editor pane has keyboard focus. We use the stable egui Id associated
    /// with the editor's TextEdit widget.
    fn is_editor_focused(state: &AppState, ctx: &egui::Context) -> bool {
        let Some(doc) = state.active_document() else {
            return false;
        };
        let workspace_root = state.workspace.data.as_ref().map(|ws| ws.root.as_path());
        let editor_id =
            crate::editor_undo::EditorUndoIdentity::text_edit_id(workspace_root, &doc.path);
        ctx.memory(|mem| mem.focused().is_some_and(|id| id == editor_id))
    }

    /// WHY: Preview / fullscreen / slideshow modes are treated as a dedicated
    /// Preview context so that presentation-specific shortcuts can fire.
    fn is_preview_focused(state: &AppState) -> bool {
        state.layout.show_slideshow
    }
    /// WHY: Determines whether the given command context is compatible with the
    /// currently active context. Global commands fire in any non-Recording context.
    /// Other commands fire only when active_context matches exactly.
    pub fn context_allows(
        command_context: ShortcutContext,
        active_context: ShortcutContext,
    ) -> bool {
        match active_context {
            ShortcutContext::Recording => false,
            ShortcutContext::Modal => {
                /* WHY: In Modal context only Modal-scoped commands fire.
                Currently no commands have Modal context; the palette handles
                its own key input directly. */
                command_context == ShortcutContext::Modal
            }
            other => command_context == ShortcutContext::Global || command_context == other,
        }
    }
}

#[cfg(test)]
#[path = "shortcut_context_tests.rs"]
mod tests;
