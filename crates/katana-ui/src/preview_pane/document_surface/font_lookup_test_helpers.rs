use super::*;
pub(super) fn disconnected_lookup(
    ctx: &egui::Context,
    results: mpsc::Receiver<FontLookupResult>,
) -> DocumentFontLookup {
    let manager = DocumentFontLeaseManager::from_context(ctx).expect("registry");
    DocumentFontLookup {
        surface_generation: 0,
        lookup_generation: 0,
        requests: Vec::new(),
        diagnostics: Vec::new(),
        failure: None,
        retry_pending: false,
        lease: Some(manager.lease(ctx)),
        pending: Some(FontLookupJob {
            cancelled: Arc::new(AtomicBool::new(false)),
            results,
        }),
    }
}

pub(super) fn paint_loading(ctx: &egui::Context) {
    let mut output = ctx.run_ui(Default::default(), |ui| {
        ui.label(
            &crate::i18n::I18nOps::get()
                .preview
                .spreadsheet_filter
                .loading,
        );
    });
    assert!(!output.shapes.is_empty());
    output.textures_delta.clear();
}
