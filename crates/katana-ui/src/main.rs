#![windows_subsystem = "windows"]
#![allow(clippy::useless_vec)]
#![allow(unsafe_op_in_unsafe_fn)]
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
    clippy::unimplemented,
    clippy::cognitive_complexity
)]

#[cfg(not(test))]
use katana_ui::shell::KatanaApp;

mod native_graphics;
#[cfg(not(test))]
mod window_setup;
#[cfg(not(test))]
use window_setup::{initial_window_size, load_icon, min_window_size};

mod startup;
#[cfg(not(test))]
fn main() -> eframe::Result<()> {
    initialize_process();
    let startup = startup::Startup::load();
    let native_options = native_options();
    #[cfg(windows)]
    let _resize_creation_hook = native_graphics::NativeGraphicsOps::install_resize_creation_hook();

    eframe::run_native(
        "KatanA",
        native_options,
        Box::new(|cc| {
            #[cfg(windows)]
            native_graphics::NativeGraphicsOps::install_resize_filter(cc);
            let state = startup.initialize(&cc.egui_ctx);
            #[cfg(target_os = "macos")]
            install_native_menu();
            katana_ui::shell_ui::ShellUiOps::update_native_menu_strings_from_i18n();

            /* WHY: 更新元の整理は実アプリ起動の責務とし、文書検査用の生成では実行しない。 */
            katana_core::update::UpdateCleanupOps::perform_background_cleanup();
            let mut app = KatanaApp::new(state);

            app.about_icon = load_about_icon(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(not(test))]
fn initialize_process() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "katana_ui=info,katana_core=info".parse().unwrap()),
        )
        .init();

    tracing::info!("Starting KatanA");

    #[cfg(target_os = "macos")]
    unsafe {
        katana_ui::native_menu::NativeMenuOps::set_process_name();
    }
}
#[cfg(not(test))]
fn native_options() -> eframe::NativeOptions {
    let mut native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("KatanA")
            .with_icon(load_icon())
            .with_inner_size(initial_window_size())
            .with_min_inner_size(min_window_size())
            .with_maximized(true),
        centered: true,
        ..Default::default()
    };
    native_graphics::NativeGraphicsOps::configure_presentation(&mut native_options);

    native_options
}
#[cfg(all(not(test), target_os = "macos"))]
fn install_native_menu() {
    unsafe {
        katana_ui::native_menu::NativeMenuOps::setup();
        let png_bytes = include_bytes!("../../../assets/icon.iconset/icon_512x512.png");
        katana_ui::native_menu::NativeMenuOps::set_app_icon_png(
            png_bytes.as_ptr(),
            png_bytes.len(),
        );
    }
}
#[cfg(not(test))]
fn load_about_icon(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let icon_png = include_bytes!("../../../assets/icon.iconset/icon_128x128.png");
    match image::load_from_memory(icon_png) {
        Ok(icon_image) => {
            let rgba = icon_image.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let pixels = rgba.into_raw();
            let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
            let texture = ctx.load_texture("about_icon", color_image, egui::TextureOptions::LINEAR);
            Some(texture)
        }
        Err(e) => {
            tracing::warn!("Failed to load about icon from memory: {}", e);
            None
        }
    }
}
pub mod gui_setup;
use gui_setup::GuiSetupOps;

#[cfg(test)]
mod startup_tests;
#[cfg(test)]
mod tests {
    #[test]
    fn update_cleanup_belongs_to_native_host_not_app_constructor() {
        let constructor = include_str!("shell/mod.rs");
        assert!(!constructor.contains("UpdateCleanupOps::perform_background_cleanup"));
        let host = include_str!("main.rs")
            .split("Box::new(|cc| {")
            .nth(1)
            .expect("native AppCreator")
            .split("Ok(Box::new(app))")
            .next()
            .expect("native AppCreator body");
        let cleanup = "UpdateCleanupOps::perform_background_cleanup";
        assert_eq!(host.matches(cleanup).count(), 1);
        assert!(
            host.find(cleanup).expect("host cleanup")
                < host
                    .find("KatanaApp::new(state)")
                    .expect("host app creation")
        );
    }
}
