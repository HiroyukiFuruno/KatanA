use super::types::*;
use eframe::egui;

use super::types::PreviewPane;

fn apply_section_msg(
    sections: &mut [RenderedSection],
    lifecycle: &mut [SectionLifecycle],
    ordinal: usize,
    section: RenderedSection,
) {
    if ordinal < sections.len() {
        sections[ordinal] = section;
        if ordinal < lifecycle.len() {
            lifecycle[ordinal].is_loaded = true;
        }
    }
}

impl PreviewPane {
    fn finalize_disconnected_renders(&mut self) {
        for slot in &mut self.sections {
            if let RenderedSection::Pending {
                kind,
                source,
                source_lines,
            } = slot.clone()
            {
                *slot = RenderedSection::Error {
                    kind,
                    _source: source,
                    message: "Diagram render worker disconnected before producing a result."
                        .to_string(),
                    source_lines,
                };
            }
        }

        self.is_loading = false;
        self.render_rx = None;
    }

    fn drain_render_messages(&mut self) -> bool {
        let Some(rx) = self.render_rx.as_ref() else {
            return false;
        };
        loop {
            match rx.try_recv() {
                Ok(RenderMessage::Section {
                    generation,
                    ordinal,
                    section,
                }) if generation == self.session_generation => {
                    apply_section_msg(
                        &mut self.sections,
                        &mut self.section_lifecycle,
                        ordinal,
                        section,
                    );
                }
                Ok(RenderMessage::Section { .. }) => {}
                Ok(RenderMessage::ReduceConcurrency) => {
                    self.concurrency_reduction_requested = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return false,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return true,
            }
        }
    }

    pub(crate) fn poll_renders(&mut self, ctx: &egui::Context) {
        self.poll_canvas_request(ctx);
        self.poll_html_browser(ctx);
        if self.local_image_loader.poll(ctx.cumulative_frame_nr()) {
            ctx.request_repaint();
        }

        if self.render_rx.is_some() {
            if self.drain_render_messages() {
                self.finalize_disconnected_renders();
            }
        } else {
            self.is_loading = self.document_intake.is_some() || self.canvas_request.is_some();
        }
    }

    pub fn wait_for_renders(&mut self) {
        while self.render_rx.is_some() {
            if self.drain_render_messages() {
                self.finalize_disconnected_renders();
                break;
            }

            if self
                .sections
                .iter()
                .any(|s| matches!(s, RenderedSection::Pending { .. }))
            {
                std::thread::sleep(std::time::Duration::from_millis(RENDER_POLL_INTERVAL_MS));
            } else {
                self.render_rx = None;
                break;
            }
        }
    }
}
