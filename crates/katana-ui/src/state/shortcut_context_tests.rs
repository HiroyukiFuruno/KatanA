use super::*;
use katana_core::document::Document;

fn state_with_active_doc() -> AppState {
    let mut state = AppState::new(
        Default::default(),
        Default::default(),
        Default::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    state
        .document
        .open_documents
        .push(Document::new("/tmp/editor.md", ""));
    state.document.active_doc_idx = Some(0);
    state
}

#[test]
fn global_context_fires_in_global_active() {
    assert!(ShortcutContextResolver::context_allows(
        ShortcutContext::Global,
        ShortcutContext::Global
    ));
}

#[test]
fn global_context_fires_in_editor_active() {
    assert!(ShortcutContextResolver::context_allows(
        ShortcutContext::Global,
        ShortcutContext::Editor
    ));
}

#[test]
fn global_context_fires_in_preview_active() {
    assert!(ShortcutContextResolver::context_allows(
        ShortcutContext::Global,
        ShortcutContext::Preview
    ));
}

#[test]
fn global_does_not_fire_in_recording() {
    assert!(!ShortcutContextResolver::context_allows(
        ShortcutContext::Global,
        ShortcutContext::Recording
    ));
}

#[test]
fn global_does_not_fire_in_modal() {
    assert!(!ShortcutContextResolver::context_allows(
        ShortcutContext::Global,
        ShortcutContext::Modal
    ));
}

#[test]
fn editor_context_fires_in_editor_active() {
    assert!(ShortcutContextResolver::context_allows(
        ShortcutContext::Editor,
        ShortcutContext::Editor
    ));
}

#[test]
fn editor_context_does_not_fire_in_global_active() {
    assert!(!ShortcutContextResolver::context_allows(
        ShortcutContext::Editor,
        ShortcutContext::Global
    ));
}

#[test]
fn editor_context_does_not_fire_in_recording() {
    assert!(!ShortcutContextResolver::context_allows(
        ShortcutContext::Editor,
        ShortcutContext::Recording
    ));
}

#[test]
fn editor_context_does_not_fire_in_modal() {
    assert!(!ShortcutContextResolver::context_allows(
        ShortcutContext::Editor,
        ShortcutContext::Modal
    ));
}

#[test]
fn preview_context_fires_in_preview_active() {
    assert!(ShortcutContextResolver::context_allows(
        ShortcutContext::Preview,
        ShortcutContext::Preview
    ));
}

#[test]
fn preview_context_does_not_fire_in_editor_active() {
    assert!(!ShortcutContextResolver::context_allows(
        ShortcutContext::Preview,
        ShortcutContext::Editor
    ));
}

#[test]
fn modal_context_fires_in_modal_active() {
    assert!(ShortcutContextResolver::context_allows(
        ShortcutContext::Modal,
        ShortcutContext::Modal
    ));
}

#[test]
fn recording_context_never_fires() {
    assert!(!ShortcutContextResolver::context_allows(
        ShortcutContext::Recording,
        ShortcutContext::Recording
    ));
    assert!(!ShortcutContextResolver::context_allows(
        ShortcutContext::Recording,
        ShortcutContext::Global
    ));
}

#[test]
fn resolve_returns_editor_when_active_document_text_edit_has_focus() {
    let state = state_with_active_doc();
    let ctx = egui::Context::default();
    ctx.memory_mut(|mem| {
        mem.request_focus(egui::Id::new((
            "editor_text_edit",
            std::path::Path::new("/tmp/editor.md"),
        )));
    });

    assert_eq!(
        ShortcutContextResolver::resolve(&state, &ctx),
        ShortcutContext::Editor
    );
}

#[test]
fn resolve_ignores_text_edit_focus_for_other_document() {
    let state = state_with_active_doc();
    let ctx = egui::Context::default();
    ctx.memory_mut(|mem| {
        mem.request_focus(egui::Id::new((
            "editor_text_edit",
            std::path::Path::new("/tmp/other.md"),
        )));
    });

    assert_eq!(
        ShortcutContextResolver::resolve(&state, &ctx),
        ShortcutContext::Global
    );
}

#[test]
fn resolve_ignores_editor_focus_without_active_document() {
    let state = AppState::new(
        Default::default(),
        Default::default(),
        Default::default(),
        std::sync::Arc::new(katana_platform::InMemoryCacheService::default()),
    );
    let ctx = egui::Context::default();
    ctx.memory_mut(|mem| mem.request_focus(egui::Id::new("editor_text_edit")));

    assert_eq!(
        ShortcutContextResolver::resolve(&state, &ctx),
        ShortcutContext::Global
    );
}
