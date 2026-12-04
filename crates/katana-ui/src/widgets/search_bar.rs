use crate::icon::{Icon, IconSize};
use eframe::egui;

mod layout;
mod params;
mod toggle;

use params::SearchParamsRef;

const ICON_OPACITY: f32 = 0.5;

pub struct SearchBar<'a> {
    params: SearchParamsRef<'a>,
    hint_text: Option<egui::WidgetText>,
    desired_width: Option<f32>,
    text_color: Option<egui::Color32>,
    show_search_icon: bool,
    show_toggles: bool,
    id_source: Option<egui::Id>,
}

impl<'a> SearchBar<'a> {
    pub fn new(params: &'a mut crate::state::search::SearchParams) -> Self {
        Self {
            params: SearchParamsRef::Full(params),
            hint_text: None,
            desired_width: None,
            text_color: None,
            show_search_icon: true,
            show_toggles: true,
            id_source: None,
        }
    }

    pub fn simple(query: &'a mut String) -> Self {
        Self {
            params: SearchParamsRef::Simple(query),
            hint_text: None,
            desired_width: None,
            text_color: None,
            show_search_icon: false,
            show_toggles: false,
            id_source: None,
        }
    }

    pub fn id_source(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_source = Some(egui::Id::new(id));
        self
    }

    pub fn show_search_icon(mut self, enabled: bool) -> Self {
        self.show_search_icon = enabled;
        self
    }

    pub fn show_toggles(mut self, enabled: bool) -> Self {
        self.show_toggles = enabled;
        self
    }

    pub fn hint_text(mut self, hint: impl Into<egui::WidgetText>) -> Self {
        self.hint_text = Some(hint.into());
        self
    }

    pub fn desired_width(mut self, width: f32) -> Self {
        self.desired_width = Some(width);
        self
    }

    pub fn text_color(mut self, color: egui::Color32) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn show(mut self, ui: &mut egui::Ui) -> egui::Response {
        let frame = egui::Frame::NONE
            .fill(ui.visuals().extreme_bg_color)
            .inner_margin(egui::Margin::symmetric(
                layout::PADDING_X as i8,
                layout::PADDING_Y as i8,
            ))
            .corner_radius(layout::ROUNDING_RADIUS);

        let mut changed = false;
        /* WHY: Pre-compute row_height to constrain allocate_ui_with_layout call */
        let row_height = ui.spacing().interact_size.y;

        let inner_resp = frame.show(ui, |ui| {
            let mut text_response = None;
            let content_width = layout::content_width(ui, self.desired_width);
            ui.set_max_height(row_height);
            ui.set_min_width(content_width);
            ui.set_max_width(content_width);

            /* WHY: Determine ID FIRST, before drawing any conditional widgets that could offset next_auto_id */
            let id_source = self.id_source.unwrap_or_else(|| ui.next_auto_id());
            let has_toggles = self.show_toggles && matches!(self.params, SearchParamsRef::Full(_));
            let query_empty = self.params.query().is_empty();

            ui.allocate_ui_with_layout(
                egui::vec2(content_width, row_height),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = layout::ITEM_SPACING;
                let icon_slot_width = ui.spacing().icon_width;
                if self.show_search_icon {
                    let icon_response = ui.add_sized(
                        [icon_slot_width, row_height],
                        Icon::Search
                            .image(IconSize::Small)
                            .tint(ui.visuals().text_color().gamma_multiply(ICON_OPACITY)),
                    );
                    icon_response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::accesskit::Role::Image,
                            ui.is_enabled(),
                            crate::i18n::I18nOps::get().search.command_global_search.clone(),
                        )
                    });
                } else {
                    /* WHY: Preserve text alignment when the icon is hidden. */
                    ui.add_space(icon_slot_width);
                }

                let trailing_width = layout::trailing_width(ui, has_toggles, !query_empty);
                let text_width =
                    (content_width - icon_slot_width - trailing_width)
                        .max(layout::MIN_TEXT_INPUT_WIDTH);
                let mut text_edit = egui::TextEdit::singleline(self.params.query_mut())
                    .id_source(id_source)
                    .desired_width(text_width)
                    .frame(egui::Frame::NONE);
                if let Some(color) = self.text_color {
                    text_edit = text_edit.text_color(color);
                }
                if let Some(hint) = self.hint_text.take() {
                    text_edit = text_edit.hint_text(hint);
                }
                let resp = ui.add(text_edit);
                if resp.changed() {
                    changed = true;
                }
                text_response = Some(resp);

                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), row_height),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        if has_toggles
                            && let Some((match_case, match_word, use_regex)) = self.params.toggles()
                        {
                            toggle::render(ui, Icon::MatchCase, match_case, &mut changed);
                            toggle::render(ui, Icon::WholeWord, match_word, &mut changed);
                            toggle::render(ui, Icon::UseRegex, use_regex, &mut changed);
                        }
                        if !query_empty {
                            let clear_response = ui.add(Icon::Close.button(ui, IconSize::Small));
                            clear_response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::accesskit::Role::Button,
                                    ui.is_enabled(),
                                    crate::i18n::I18nOps::get()
                                        .preview
                                        .spreadsheet_filter
                                        .clear
                                        .clone(),
                                )
                            });
                            if clear_response.clicked() {
                                self.params.query_mut().clear();
                                changed = true;
                            }
                        }
                    },
                );
            });
            text_response.expect("TextEdit must be drawn")
        });

        let mut final_resp = inner_resp.inner;
        if final_resp.has_focus() {
            let stroke = egui::Stroke::new(1.0, ui.visuals().selection.bg_fill);
            /* WHY: Draw border inside frame bounds to prevent expansion */
            let rect = inner_resp.response.rect.shrink(stroke.width);
            ui.painter().add(egui::Shape::rect_stroke(
                rect,
                layout::ROUNDING_RADIUS,
                stroke,
                egui::StrokeKind::Inside,
            ));
        }
        if changed {
            final_resp.mark_changed();
        }
        final_resp
    }
}
