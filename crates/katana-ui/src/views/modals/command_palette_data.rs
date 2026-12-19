use crate::app_state::AppAction;
use crate::state::command_palette::{
    CommandPaletteExecutePayload, CommandPaletteProvider, CommandPaletteResult, CommandPaletteState,
};

pub(super) fn refresh_results(
    state: &mut CommandPaletteState,
    workspace: Option<&katana_core::workspace::Workspace>,
    providers: &[Box<dyn CommandPaletteProvider>],
    context: Option<(u64, crate::state::document::ViewMode)>,
    query_changed: bool,
) {
    let context_changed = context.is_some_and(|value| state.last_operation_context != Some(value));
    if query_changed || state.results.is_empty() || context_changed {
        let action_mode = state.current_query.starts_with('>');
        let query = if action_mode {
            state.current_query[1..].trim_start()
        } else {
            &state.current_query
        };
        let mut gathered = gather_results(providers, query, workspace, action_mode);
        gathered.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        state.update_results(gathered);
        state.last_operation_context = context;
    }
}

pub(super) fn gather_results(
    providers: &[Box<dyn CommandPaletteProvider>],
    query: &str,
    workspace: Option<&katana_core::workspace::Workspace>,
    action_mode: bool,
) -> Vec<CommandPaletteResult> {
    let mut gathered = Vec::new();
    for provider in providers {
        if action_mode && provider.name() != "Commands" {
            continue;
        }
        let results = provider.search(query, workspace, None);
        if !action_mode && provider.name() == "Commands" {
            gathered.extend(
                results
                    .into_iter()
                    .filter(command_result_visible_in_normal_palette),
            );
        } else {
            gathered.extend(results);
        }
    }
    gathered
}

pub(in crate::views::modals::command_palette) fn command_result_visible_in_normal_palette(
    result: &CommandPaletteResult,
) -> bool {
    matches!(
        &result.execute_payload,
        CommandPaletteExecutePayload::DispatchAppAction(
            AppAction::IngestImageFile | AppAction::IngestClipboardImage
        )
    )
}
