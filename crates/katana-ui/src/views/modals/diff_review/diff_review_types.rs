use super::helpers::DiffReviewUi;
use crate::diff_review::{DiffReviewDecision, DiffReviewFile, DiffReviewState};

pub(super) struct ReviewViewState {
    pub(super) display_path: String,
    pub(super) counter: String,
    pub(super) can_previous: bool,
    pub(super) can_next: bool,
    pub(super) is_pending: bool,
    pub(super) can_reject_all: bool,
}

impl ReviewViewState {
    pub(super) fn from_review(review: &DiffReviewState, file: &DiffReviewFile) -> Self {
        let is_pending = file.decision == DiffReviewDecision::Pending;
        Self {
            display_path: review.current_file_display_name(),
            counter: DiffReviewUi::counter_text(review.current_index + 1, review.files.len()),
            can_previous: review.can_move_previous(),
            can_next: review.can_move_next(),
            is_pending,
            can_reject_all: is_pending && review.files.len() > 1,
        }
    }
}
