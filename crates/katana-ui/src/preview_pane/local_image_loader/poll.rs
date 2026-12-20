use super::{Arc, LocalImageLoader};

impl LocalImageLoader {
    pub(crate) fn poll(&self, frame: u64) -> bool {
        self.advance_active_frame(frame);
        let mut changed = self.poll_invalidations();
        let Ok(rx) = self.inner.result_rx.lock() else {
            return false;
        };
        while let Ok(result) = rx.try_recv() {
            crate::preview_pane::image_perf::ImagePerf::emit(
                crate::preview_pane::image_perf::ImagePerf::request(
                    Arc::as_ptr(&self.inner) as usize,
                    result.generation,
                    result.revision,
                ),
                "result_collected",
                &result.key.path,
                format_args!("success={}", result.image.is_ok()),
            );
            if result.generation != self.generation()
                || result.revision != self.path_revision(&result.key.path)
            {
                continue;
            }
            changed = true;
            self.remove_pending(&result.key);
            self.store_result_with_source_bytes(result.key, result.image, result.source_bytes);
        }
        changed
    }
}
