mod controls;
mod controls_sheet_tabs;
mod debug_log;
mod font_lookup;
mod font_lookup_types;
mod font_lookup_worker;
mod font_requests;
mod local_intake;
mod office_cache;
mod office_open;
pub(crate) use office_cache::OfficeCache;
#[cfg(test)]
mod office_cache_tests;
mod page_navigation;
mod painter;
mod painter_grid;
mod painter_grid_border_style;
mod painter_grid_borders;
mod painter_grid_borders_paint;
mod painter_grid_conditional;
mod painter_grid_style;
mod painter_grid_text;
mod painter_page;
mod pane;
mod render;
mod render_events;
mod render_inspection;
mod render_support;
mod slideshow;
mod source;
mod source_io;
mod source_revision;
mod spreadsheet_filter_controls;
mod startup;
mod types;
mod worker;
mod worker_border_projection;
mod worker_cancellation;
mod worker_lifecycle;
mod worker_memory;
mod worker_session;
mod worker_support;

pub(crate) use local_intake::LocalDocumentIntake;
pub(crate) use source::DocumentSurfaceSource;
pub(crate) use types::{DocumentFailure, DocumentSurface};
pub(crate) use worker_lifecycle::DocumentWorkerLifecycle;

#[cfg(test)]
mod failure_tests;
#[cfg(test)]
mod painter_tests;
#[cfg(test)]
#[path = "render_command_queue_tests.rs"]
mod render_command_queue_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod worker_tests;
