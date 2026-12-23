use crate::integration::harness_utils::{
    flatten_clipped_shapes, fresh_temp_dir, setup_harness, wait_for_workspace_load,
};
use crate::tab_bar_visual_helpers::{
    document_tab_border, leading_icon_rect_for_label, matching_border_rect,
    maybe_trailing_control_rect_for_label, open_document_names, topmost_label_rect,
    trailing_control_rect_for_label, workspace_name, workspace_tab_border_rects,
};
use eframe::egui;
use egui_kittest::kittest::Queryable;
use katana_ui::app_state::AppAction;

const TAB_VISIBLE_RIGHT_LIMIT: f32 = 1150.0;

#[path = "workspace_controls.rs"]
mod workspace_controls;

#[path = "workspace_drag.rs"]
mod workspace_drag;

#[path = "workspace_hover.rs"]
mod workspace_hover;

#[path = "pinned_workspace.rs"]
mod pinned_workspace;

#[path = "breadcrumb_layout.rs"]
mod breadcrumb_layout;

#[path = "document_controls.rs"]
mod document_controls;

#[path = "document_close.rs"]
mod document_close;

#[path = "document_spacing.rs"]
mod document_spacing;

#[path = "document_navigation.rs"]
mod document_navigation;

#[path = "bar_interaction_support.rs"]
mod bar_interaction_support;
use bar_interaction_support::*;
