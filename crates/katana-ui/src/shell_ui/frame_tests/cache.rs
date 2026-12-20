use super::*;
use eframe::App as _;
struct CountingBytesLoader {
    forget_all_calls: Arc<AtomicUsize>,
}

impl BytesLoader for CountingBytesLoader {
    fn id(&self) -> &str {
        egui::generate_loader_id!(CountingBytesLoader)
    }

    fn load(&self, _ctx: &egui::Context, _uri: &str) -> BytesLoadResult {
        Err(LoadError::NotSupported)
    }

    fn forget(&self, _uri: &str) {}

    fn forget_all(&self) {
        self.forget_all_calls.fetch_add(1, Ordering::SeqCst);
    }

    fn byte_size(&self) -> usize {
        0
    }

    fn has_pending(&self) -> bool {
        false
    }
}

#[test]
fn refresh_diagrams_update_clears_image_caches() {
    let ctx = test_context();
    let mut frame = eframe::Frame::_new_kittest();
    let path = PathBuf::from("/tmp/refresh-cache.md");
    let mut app = app_with_preview_doc(&path, "# Refresh cache");
    let forget_all_calls = Arc::new(AtomicUsize::new(0));

    ctx.add_bytes_loader(Arc::new(CountingBytesLoader {
        forget_all_calls: Arc::clone(&forget_all_calls),
    }));
    app.pending_action = AppAction::RefreshDiagrams;

    let _ = ctx.run_ui(test_input(egui::vec2(1200.0, 800.0)), |ui| {
        app.ui(ui, &mut frame);
    });

    assert!(
        forget_all_calls.load(Ordering::SeqCst) >= 1,
        "RefreshDiagrams must clear image caches before rerendering preview"
    );
}
