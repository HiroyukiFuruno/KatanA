mod paint;
use crate::app_state::AppAction;
use crate::shell::EDITOR_INITIAL_VISIBLE_ROWS;
use eframe::egui;

use super::toolbar_popup::ToolbarPopup;
use super::types::EditorLogicOps;

use super::{EditorContent, types::EditorColors};
use egui::text_edit::TextEditOutput;
use katana_core::document::Document;
/* WHY: Extra width accommodates the diagnostic gutter icon (14px) + margin without
 * overlapping the line numbers. Increased from 40 to 52. */
const LINE_NUMBER_MARGIN: f32 = 52.0;

struct EditSnapshot {
    focused: bool,
    intercepted: bool,
    events: Vec<egui::Event>,
    cursor: Option<egui::text::CCursorRange>,
}
impl EditorContent<'_> {
    pub(super) fn render_edit(
        &mut self,
        ui: &mut egui::Ui,
        doc: &Document,
        buffer: &mut String,
        editor_font_size: f32,
        colors: EditorColors,
    ) -> egui::InnerResponse<(egui::AtomLayoutResponse, Vec<f32>)> {
        ui.horizontal_top(|ui| {
            let (ln_rect, _) =
                ui.allocate_exact_size(egui::vec2(LINE_NUMBER_MARGIN, 0.0), egui::Sense::hover());

            let editable = !doc.is_reference;
            let editor_id = crate::editor_undo::EditorUndoIdentity::text_edit_id(
                self.workspace_root,
                &doc.path,
            );
            let before = self.before_edit(ui, editor_id);
            let output = Self::text_widget(ui, buffer, editor_id, editable, editor_font_size);
            self.post_edit_ui(ui, doc, buffer, &output, ln_rect, colors);
            let response = output.response;
            let galley = output.galley;
            self.dispatch_edit(ui, buffer, &response, editable, before);
            EditorLogicOps::handle_scroll_to_line(ui, self.scroll, buffer, &response, &galley);
            let anchors = EditorLogicOps::extract_line_anchors(&galley);
            (response, anchors)
        })
    }
    fn before_edit(&self, ui: &egui::Ui, editor_id: egui::Id) -> EditSnapshot {
        let response_had_focus_before_edit =
            ui.memory(|mem| mem.focused().is_some_and(|id| id == editor_id));
        let clipboard_image_paste_intercepted =
            super::paste::EditorPasteOps::intercept_clipboard_image_paste(
                ui.ctx(),
                response_had_focus_before_edit,
                crate::app::action::clipboard_image::ClipboardImageOps::has_image_payload,
            );
        let events_before_edit = ui.input(|input| input.events.clone());
        EditSnapshot {
            focused: response_had_focus_before_edit,
            intercepted: clipboard_image_paste_intercepted,
            events: events_before_edit,
            cursor: *self.cursor_range_out,
        }
    }
    fn text_widget(
        ui: &mut egui::Ui,
        buffer: &mut String,
        editor_id: egui::Id,
        editable: bool,
        editor_font_size: f32,
    ) -> TextEditOutput {
        let text_edit = egui::TextEdit::multiline(buffer)
            .id(editor_id)
            .interactive(editable)
            .font(egui::FontId::monospace(editor_font_size))
            .desired_width(f32::INFINITY)
            .desired_rows(EDITOR_INITIAL_VISIBLE_ROWS)
            .margin(egui::Margin {
                left: 0,
                right: LINE_NUMBER_MARGIN as i8,
                top: 0,
                bottom: 0,
            })
            .frame(egui::Frame::NONE);
        text_edit.show(ui)
    }
    fn post_edit_ui(
        &mut self,
        ui: &mut egui::Ui,
        doc: &Document,
        buffer: &str,
        output: &TextEditOutput,
        ln_rect: egui::Rect,
        colors: EditorColors,
    ) {
        let editable = !doc.is_reference;
        super::context_menu::EditorContextMenu::render(
            &output.response,
            self.action,
            &doc.path,
            editable,
            output.cursor_range,
        );
        let popup_cursor_range = output.cursor_range.or(*self.cursor_range_out);
        self.cursor(ui, buffer, output);
        let hovered = self.decorate(ui, buffer, output, ln_rect, colors);
        ToolbarPopup::show(
            ui,
            self.action,
            &output.response,
            &output.galley,
            popup_cursor_range,
            editable,
            hovered,
        );
    }
    fn cursor(&mut self, ui: &mut egui::Ui, buffer: &str, text_output: &TextEditOutput) {
        let response = &text_output.response;
        if let Some(range) = text_output.cursor_range {
            *self.cursor_range_out = Some(range);
        }

        if let Some(cursor_range) = self.pending_cursor {
            EditorLogicOps::apply_pending_cursor(ui, response.id, cursor_range);
        }

        if self.sync_scroll
            && response.clicked()
            && let Some(c) = text_output.cursor_range
        {
            let line = EditorLogicOps::char_index_to_line(buffer, c.primary.index.into());
            self.scroll.scroll_to_line = Some(line);
        }
    }
    fn dispatch_edit(
        &mut self,
        ui: &egui::Ui,
        buffer: &str,
        response: &egui::Response,
        editable: bool,
        before: EditSnapshot,
    ) {
        let text_changed = response.changed();
        let response_has_focus_after_edit = response.has_focus()
            || ui.memory(|mem| mem.focused().is_some_and(|id| id == response.id));
        let should_ingest_clipboard_image = ui.input(|input| {
            EditorLogicOps::editor_clipboard_image_paste_requested_from_event_snapshots(
                before.focused,
                response_has_focus_after_edit,
                text_changed,
                &before.events,
                &input.events,
            )
        });
        if editable && before.intercepted {
            *self.action = AppAction::IngestClipboardImage;
        } else if editable && should_ingest_clipboard_image {
            if text_changed {
                *self.cursor_range_out = before.cursor;
            }
            *self.action = AppAction::IngestClipboardImage;
        } else if text_changed {
            *self.action = AppAction::UpdateBuffer(buffer.to_owned());
        }
    }
}
