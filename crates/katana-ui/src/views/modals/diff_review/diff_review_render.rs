use super::{DiffReviewModal, ReviewViewState};
use crate::app_state::AppAction;
use crate::diff_review::DiffReviewFile;
use crate::views::diff_viewer::DiffViewerAction;
use eframe::egui;
use katana_platform::DiffViewMode;

const FOOTER_TOP_SPACING: f32 = 12.0;
const MIN_DIFF_VIEWER_HEIGHT: f32 = 200.0;

impl<'a> DiffReviewModal<'a> {
    pub(super) fn render_viewer(
        ui: &mut egui::Ui,
        file: &DiffReviewFile,
        path: &str,
        mode: &mut DiffViewMode,
    ) {
        if let Some(DiffViewerAction::ChangeMode(next_mode)) =
            Self::show_diff_viewer(ui, file, *mode, Some(path.to_string()))
        {
            *mode = next_mode;
        }
        ui.add_space(FOOTER_TOP_SPACING);
    }

    pub(super) fn render_tab_body(
        ui: &mut egui::Ui,
        file: &DiffReviewFile,
        messages: &crate::i18n::DiffReviewMessages,
        state: &ReviewViewState,
        mode: &mut DiffViewMode,
    ) -> (Option<AppAction>, bool, bool) {
        let (previous, next) = super::helpers::DiffReviewUi::show_review_header(
            ui,
            &state.counter,
            state.can_previous,
            state.can_next,
            messages,
        );
        let footer_h =
            ui.spacing().interact_size.y + ui.spacing().item_spacing.y + FOOTER_TOP_SPACING;
        let diff_h = (ui.available_height() - footer_h).max(MIN_DIFF_VIEWER_HEIGHT);
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), diff_h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                if let Some(DiffViewerAction::ChangeMode(next_mode)) =
                    Self::show_diff_viewer(ui, file, *mode, Some(state.display_path.clone()))
                {
                    *mode = next_mode;
                }
            },
        );
        ui.add_space(FOOTER_TOP_SPACING);
        let action = super::helpers::DiffReviewUi::show_footer(
            ui,
            state.is_pending,
            state.can_reject_all,
            messages,
        );
        (action, previous, next)
    }
}
