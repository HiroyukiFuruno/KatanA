#![allow(dead_code)]
mod clipboard_file_url;
pub(crate) mod clipboard_image;
#[cfg(target_os = "macos")]
mod clipboard_image_macos;
mod closed_preview_memory;
mod demo_bundle;
mod dispatch;
mod dispatch_panels;
mod dispatch_preview_operation;
mod dispatch_secondary;
mod dispatch_tertiary;
mod file_open;
mod file_open_dialog;
mod file_open_policy;
mod html_navigation;
mod html_navigation_document;
mod image_ingest;
mod language;
mod lifecycle;
#[cfg(test)]
#[path = "lifecycle_tests.rs"]
mod lifecycle_tests;
mod process_authoring;
mod process_demo;
mod process_demo_group;
mod process_diagnostics;
#[cfg(test)]
mod process_diagnostics_tests;
mod process_document;
mod process_fs_nodes;
mod process_group_lifecycle;
mod process_groups;
mod process_groups_identity;
mod process_helpers;
mod process_linter;
mod process_markdown_diagnostics;
mod process_markdown_formatting;
mod process_markdown_formatting_paths;
mod process_reorder;
mod process_tabs;
mod process_update;
mod refresh_content;
mod url_source;

#[cfg(test)]
mod process_markdown_formatting_tests;

pub(crate) use file_open::FileOpenOps;
pub(crate) use lifecycle::ActionOps;

#[cfg(test)]
mod closed_preview_memory_tests;
