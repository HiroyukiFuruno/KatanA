use crate::integration::harness_utils::{fresh_temp_dir, setup_harness, wait_for_workspace_load};
use egui_kittest::kittest::Queryable;
use katana_ui::app_state::AppAction;
use katana_ui::i18n::I18nOps;

#[path = "toc_visibility.rs"]
mod toc_visibility;

#[path = "toc_truncation.rs"]
mod toc_truncation;
