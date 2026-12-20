mod diff_review_render;
mod diff_review_types;
mod helpers;
use crate::app_state::AppAction;
use crate::diff_review::{DiffReviewFile, DiffReviewState};
use crate::views::diff_viewer::{DiffViewer, DiffViewerAction};
use diff_review_types::ReviewViewState;
use eframe::egui;
use helpers::*;
use katana_platform::DiffViewMode;

const FULLSCREEN_INSET: f32 = 8.0;
const MODAL_WIDTH: f32 = 1120.0;
const MODAL_HEIGHT: f32 = 620.0;
const FOOTER_TOP_SPACING: f32 = 12.0;
const MIN_DIFF_VIEWER_HEIGHT: f32 = 200.0;
const MODAL_INNER_MARGIN_I: i8 = 12;
const MODAL_INNER_MARGIN: f32 = 12.0;

pub(crate) struct DiffReviewModal<'a> {
    review: &'a mut DiffReviewState,
}

impl<'a> DiffReviewModal<'a> {
    pub(crate) fn new(review: &'a mut DiffReviewState) -> Self {
        Self { review }
    }

    pub(crate) fn show(self, ctx: &egui::Context) -> Option<AppAction> {
        let file = self.review.current_file().cloned()?;
        let messages = crate::i18n::I18nOps::get().diff_review.clone();
        let mut mode = self.review.mode;
        let state = ReviewViewState::from_review(self.review, &file);
        let result = Self::render_modal(ctx, &file, &messages, &state, &mut mode, self.review);
        self.review.mode = mode;
        self.review.is_fullscreen = result.1;
        if result.2 {
            self.review.move_previous();
        }
        if result.3 {
            self.review.move_next();
        }
        result.0
    }

    pub(crate) fn show_in_tab(self, ui: &mut egui::Ui) -> Option<AppAction> {
        let file = self.review.current_file().cloned()?;
        let messages = crate::i18n::I18nOps::get().diff_review.clone();
        let mut mode = self.review.mode;
        let state = ReviewViewState::from_review(self.review, &file);
        let result = Self::render_tab(ui, &file, &messages, &state, &mut mode);
        self.review.mode = mode;
        if result.1 {
            self.review.move_previous();
        }
        if result.2 {
            self.review.move_next();
        }
        result.0
    }

    fn render_modal(
        ctx: &egui::Context,
        file: &DiffReviewFile,
        messages: &crate::i18n::DiffReviewMessages,
        state: &ReviewViewState,
        mode: &mut DiffViewMode,
        review: &mut DiffReviewState,
    ) -> (Option<AppAction>, bool, bool, bool) {
        let mut navigation = (false, false);
        let mut fullscreen = review.is_fullscreen;
        let action = Self::render_modal_window(
            ctx,
            file,
            messages,
            state,
            mode,
            &mut navigation,
            &mut fullscreen,
        );
        (action, fullscreen, navigation.0, navigation.1)
    }

    fn render_modal_window(
        ctx: &egui::Context,
        file: &DiffReviewFile,
        messages: &crate::i18n::DiffReviewMessages,
        state: &ReviewViewState,
        mode: &mut DiffViewMode,
        navigation: &mut (bool, bool),
        fullscreen: &mut bool,
    ) -> Option<AppAction> {
        crate::widgets::Modal::new("diff_review_modal", &messages.title)
            .fixed_size(DiffReviewUi::modal_size(ctx, *fullscreen))
            .frame(egui::Frame::window(&ctx.global_style()).inner_margin(MODAL_INNER_MARGIN))
            .window_controls(Self::modal_controls(messages, *fullscreen))
            .show_with_controls(
                ctx,
                |ui| Self::render_modal_header(ui, state, messages, navigation),
                |ui| {
                    Self::render_viewer(ui, file, &state.display_path, mode);
                },
                |ui| {
                    DiffReviewUi::show_footer(ui, state.is_pending, state.can_reject_all, messages)
                },
                |button| match button {
                    crate::widgets::ModalWindowButton::Close => {
                        Some(AppAction::RejectAllDiffReviewFiles)
                    }
                    crate::widgets::ModalWindowButton::Fullscreen => {
                        *fullscreen = !*fullscreen;
                        None
                    }
                },
            )
    }

    fn modal_controls(
        messages: &crate::i18n::DiffReviewMessages,
        fullscreen: bool,
    ) -> crate::widgets::ModalWindowControls<'_> {
        crate::widgets::ModalWindowControls {
            is_fullscreen: fullscreen,
            show_fullscreen: true,
            close_tooltip: &messages.reject_all,
            enter_fullscreen_tooltip: &messages.enter_fullscreen,
            exit_fullscreen_tooltip: &messages.exit_fullscreen,
        }
    }

    fn render_modal_header(
        ui: &mut egui::Ui,
        state: &ReviewViewState,
        messages: &crate::i18n::DiffReviewMessages,
        navigation: &mut (bool, bool),
    ) -> Option<AppAction> {
        *navigation = DiffReviewUi::show_review_header(
            ui,
            &state.counter,
            state.can_previous,
            state.can_next,
            messages,
        );
        None
    }

    fn render_tab(
        ui: &mut egui::Ui,
        file: &DiffReviewFile,
        messages: &crate::i18n::DiffReviewMessages,
        state: &ReviewViewState,
        mode: &mut DiffViewMode,
    ) -> (Option<AppAction>, bool, bool) {
        egui::Frame::NONE
            .inner_margin(egui::Margin::same(MODAL_INNER_MARGIN_I))
            .show(ui, |ui| {
                Self::render_tab_body(ui, file, messages, state, mode)
            })
            .inner
    }

    pub(super) fn show_diff_viewer(
        ui: &mut egui::Ui,
        file: &DiffReviewFile,
        mode: DiffViewMode,
        display_path: Option<String>,
    ) -> Option<DiffViewerAction> {
        DiffViewer::new(file, mode, display_path).show(ui)
    }
}
