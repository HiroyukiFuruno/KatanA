use eframe::egui::{self, Pos2};
use katana_document_viewer::browser_session::{
    BrowserSessionAdapter, BrowserSessionUpdate, HtmlBrowserSource, HtmlBrowserViewport,
};
use std::collections::VecDeque;

const FRAME_UPDATE_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(16);
const FRAME_UPDATE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);
const HTML_BROWSER_ERROR_TEXT_PADDING: f32 = 12.0;

#[path = "image_html_surface_close.rs"]
mod close;
#[path = "image_html_surface_construction.rs"]
mod construction;

#[path = "image_html_surface_failure.rs"]
mod failure;
#[path = "image_html_surface_frame.rs"]
mod frame;
#[path = "image_html_surface_geometry.rs"]
mod geometry;
#[path = "image_html_surface_input.rs"]
mod input;
#[path = "image_html_surface_input_test_hooks.rs"]
mod input_test_hooks;
#[path = "image_html_surface_keyboard.rs"]
mod keyboard;
#[path = "image_html_surface_navigation.rs"]
mod navigation;
#[path = "image_html_surface_pane.rs"]
mod pane;
#[path = "image_html_surface_polling.rs"]
mod polling;
#[path = "image_html_surface_session.rs"]
mod session;
#[path = "image_html_surface_state.rs"]
mod state;
#[path = "image_html_surface_view.rs"]
mod view;

use frame::BrowserFrame;
use geometry::{frame_display_size, frame_position, frame_scroll_delta};
pub(crate) use state::HtmlReceiptObservation;

pub(crate) struct HtmlBrowserSurface {
    adapter: Option<BrowserSessionAdapter>,
    /* WHY: KDV は browser worker の session ID を公開しないため、実際に起動した
     * adapter lifetime だけを KatanA 内で識別する。frame 観測回数ではない。 */
    katana_adapter_instance_id: Option<u64>,
    /* WHY: 同じ adapter の reload では KRR の frame generation が再利用され得る。
     * queued navigation 後に実 frame を受理した時だけ進め、単なる frame 回数にしない。 */
    pending_renderer_session: bool,
    katana_renderer_session_epoch: Option<u64>,
    pending_source: Option<HtmlBrowserSource>,
    frame: Option<BrowserFrame>,
    document_origin: Option<String>,
    texture: Option<egui::TextureHandle>,
    viewport: Option<HtmlBrowserViewport>,
    last_pointer_position: Option<Pos2>,
    primary_pointer_pressed: bool,
    focused: bool,
    pointer_over: bool,
    last_display_rect: Option<egui::Rect>,
    error: Option<String>,
    frame_update_deadline: Option<std::time::Instant>,
    pending_navigation_urls: VecDeque<String>,
    navigation_history: VecDeque<String>,
}

impl HtmlBrowserSurface {
    fn poll(&mut self, ctx: &egui::Context) {
        loop {
            let update = self
                .adapter
                .as_ref()
                .and_then(BrowserSessionAdapter::take_update);
            let Some(update) = update else {
                break;
            };
            self.apply_update(ctx, update);
        }

        let worker_busy = self
            .adapter
            .as_ref()
            .is_some_and(|adapter| !adapter.is_idle());
        if let Some(delay) = polling::next_poll_delay(
            &mut self.frame_update_deadline,
            worker_busy,
            std::time::Instant::now(),
        ) {
            ctx.request_repaint_after(delay);
        }
    }

    fn apply_update(&mut self, ctx: &egui::Context, update: BrowserSessionUpdate) {
        match update {
            BrowserSessionUpdate::Frame(frame) => {
                if !self.accepts_frame_viewport(frame.viewport) || !self.confirm_renderer_session()
                {
                    return;
                }
                let origin = frame.origin.as_str().to_owned();
                let accepted = BrowserFrame::for_renderer_session(
                    frame.generation,
                    frame.viewport,
                    frame.scroll_y,
                    frame.content_height,
                    frame.pixels,
                    self.katana_renderer_session_epoch,
                );
                self.accept_browser_frame(ctx, origin, accepted);
            }
            BrowserSessionUpdate::Navigation(navigation) => {
                self.pending_navigation_urls
                    .push_back(navigation.url.as_str().to_string());
            }
            BrowserSessionUpdate::Error(error) => {
                self.record_adapter_error("receive worker update", None, error);
            }
        }
    }

    fn accept_browser_frame(&mut self, ctx: &egui::Context, origin: String, frame: BrowserFrame) {
        self.record_navigation(origin.clone());
        self.document_origin = Some(origin);
        self.frame = Some(frame);
        self.update_texture(ctx);
        self.error = None;
        self.frame_update_deadline = None;
    }
    fn await_frame(&mut self) {
        self.frame_update_deadline = Some(std::time::Instant::now() + FRAME_UPDATE_TIMEOUT);
    }

    fn record_error(&mut self, error: String) {
        self.frame = None;
        self.texture = None;
        self.last_pointer_position = None;
        self.primary_pointer_pressed = false;
        self.focused = false;
        self.pointer_over = false;
        self.pending_renderer_session = false;
        self.error = Some(error);
        self.frame_update_deadline = None;
    }

    fn is_interacting(&self) -> bool {
        self.pointer_over || self.focused
    }

    fn accepts_frame_viewport(&self, frame_viewport: HtmlBrowserViewport) -> bool {
        self.viewport
            .is_none_or(|requested_viewport| requested_viewport == frame_viewport)
    }
}

#[cfg(test)]
#[path = "image_html_surface_receipt_tests.rs"]
mod receipt_tests;
#[cfg(test)]
#[path = "image_html_surface_session_tests.rs"]
mod session_tests;
#[cfg(test)]
#[path = "image_html_surface_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "image_html_surface_viewport_tests.rs"]
mod viewport_tests;
