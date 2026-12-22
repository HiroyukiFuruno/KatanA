#![deny(warnings, clippy::all)]
#![allow(
    missing_docs,
    clippy::missing_errors_doc,
    clippy::too_many_lines,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
#![warn(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::missing_errors_doc
)]

pub mod cache;
#[cfg(target_os = "macos")]
pub mod cloud_file;
mod config_path;
pub mod contract;
pub mod filesystem;
pub mod os_fonts;
pub mod os_locale;
pub mod os_theme;
pub(crate) mod save_worker;
pub mod settings;
pub use save_worker::SaveWorker;
pub mod theme;
pub mod workspace;

pub use cache::{CacheFacade, DefaultCacheService, InMemoryCacheService};
pub use contract::PlatformContractOps;
pub use filesystem::FilesystemService;
pub use os_locale::OsLocaleOps;
pub use settings::{
    AppSettings, DiffViewMode, InMemoryRepository, JsonFileRepository, MAX_FONT_SIZE,
    MIN_FONT_SIZE, PaneOrder, SettingsRepository, SettingsService, SplitDirection,
};
pub use theme::{ThemeColors, ThemeMode, ThemePreset};
