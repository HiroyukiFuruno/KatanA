use super::frame_progress::step_for_seconds;
use super::*;

pub(super) fn run_global_search(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    query: &str,
    tab: &str,
    keystroke_delay_seconds: f64,
    pause_after_seconds: f64,
) -> Result<()> {
    harness
        .state_mut()
        .trigger_action(AppAction::ToggleSearchModal);
    step_for_seconds(harness, recording.as_deref_mut(), 0.3)?;
    {
        let search = &mut harness.state_mut().app_state_mut().search;
        search.active_tab = if tab == "markdown_content" {
            katana_ui::app_state::SearchTab::MarkdownContent
        } else {
            katana_ui::app_state::SearchTab::FileName
        };
        search.focus_requested = false;
        search.file_search.query.clear();
        search.md_search.query.clear();
    }

    let mut typed = String::new();
    for ch in query.chars() {
        typed.push(ch);
        apply_global_search_query(harness, tab, &typed);
        step_for_seconds(harness, recording.as_deref_mut(), keystroke_delay_seconds)?;
    }
    step_for_seconds(harness, recording, pause_after_seconds)?;
    Ok(())
}

fn apply_global_search_query(harness: &mut Harness<'_, KatanaApp>, tab: &str, query: &str) {
    let app = harness.state_mut().app_state_mut();
    if tab == "markdown_content" {
        app.search.md_search.query = query.to_string();
        let workspace_root = app.workspace.data.as_ref().map(|ws| ws.root.clone());
        app.search.md_last_params = Some((app.search.md_search.clone(), workspace_root));
        if let Some(ws) = app.workspace.data.as_ref() {
            app.search.md_results = katana_core::search::WorkspaceSearchOps::search_workspace(
                ws,
                query,
                app.search.md_search.match_case,
                app.search.md_search.match_word,
                app.search.md_search.use_regex,
                50,
            );
        }
    } else {
        app.search.file_search.query = query.to_string();
        let mut matches = Vec::new();
        if let Some(ws) = app.workspace.data.as_ref() {
            katana_ui::shell_logic::ShellLogicOps::collect_matches(
                &ws.tree,
                &query.to_lowercase(),
                &[],
                &[],
                &ws.root,
                false,
                false,
                false,
                &mut matches,
            );
        }
        app.search.results = matches;
    }
}

pub(super) fn run_document_search(
    harness: &mut Harness<'_, KatanaApp>,
    mut recording: Option<&mut ActiveRecording>,
    query: &str,
    next_count: u32,
    keystroke_delay_seconds: f64,
    pause_after_seconds: f64,
) -> Result<()> {
    harness.state_mut().trigger_action(AppAction::OpenDocSearch);
    step_for_seconds(harness, recording.as_deref_mut(), 0.25)?;

    let mut typed = String::new();
    for ch in query.chars() {
        typed.push(ch);
        {
            let search = &mut harness.state_mut().app_state_mut().search;
            search.doc_search.query = typed.clone();
        }
        harness
            .state_mut()
            .trigger_action(AppAction::DocSearchQueryChanged);
        step_for_seconds(harness, recording.as_deref_mut(), keystroke_delay_seconds)?;
    }

    for _ in 0..next_count {
        harness.state_mut().trigger_action(AppAction::DocSearchNext);
        step_for_seconds(harness, recording.as_deref_mut(), 0.25)?;
    }

    step_for_seconds(harness, recording, pause_after_seconds)?;
    Ok(())
}
