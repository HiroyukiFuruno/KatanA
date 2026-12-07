use crate::shell::*;
use std::path::PathBuf;

impl KatanaApp {
    /// Ingest an image file from the local filesystem.
    pub(crate) fn handle_action_ingest_image_file(&mut self) {
        if crate::shell_ui::ShellUiOps::is_headless() {
            self.pending_dialog_action = Some(crate::app_state::AppAction::IngestImageFile);
            self.file_dialog.pick_file();
            return;
        }

        let file_result = std::panic::catch_unwind(|| {
            rfd::FileDialog::new()
                .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
                .pick_file()
        });

        match file_result {
            Ok(Some(source_path)) => {
                let Ok(bytes) = std::fs::read(&source_path) else {
                    return;
                };
                let ext = source_path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("png");
                self.process_image_ingest(&bytes, ext);
            }
            Ok(None) => {}
            Err(_) => {
                self.pending_dialog_action = Some(crate::app_state::AppAction::IngestImageFile);
                self.file_dialog.pick_file();
            }
        }
    }

    /// Ingest an image from the clipboard.
    pub(crate) fn handle_action_ingest_clipboard_image(&mut self) {
        if !super::clipboard_image::ClipboardImageOps::has_image_payload() {
            return;
        }

        match super::clipboard_image::ClipboardImageOps::read_image_payload() {
            Ok(payload) => self.process_image_ingest(&payload.bytes, payload.extension),
            Err(err) => {
                tracing::warn!("Clipboard image ingest failed: {err}");
                self.state.layout.status_message = Some((
                    format!(
                        "{}: {err}",
                        crate::i18n::I18nOps::get()
                            .search
                            .command_ingest_clipboard_image
                    ),
                    crate::app_state::StatusType::Error,
                ));
            }
        }
    }

    /// Process the ingested image bytes: save to asset dir and insert markdown tag.
    pub(crate) fn process_image_ingest(&mut self, source_bytes: &[u8], extension: &str) {
        let Some((dest_path, md_path, create_directory)) = self.prepare_image_ingest(extension)
        else {
            return;
        };

        let Some(md_path) =
            save_ingested_image(&dest_path, md_path, source_bytes, create_directory)
        else {
            return;
        };

        let md_text = format!("![]({})", md_path);
        self.handle_action_insert_raw_markdown(&md_text);
        self.pending_action = crate::app_state::AppAction::RefreshExplorer;
    }

    fn prepare_image_ingest(&mut self, extension: &str) -> Option<(PathBuf, String, bool)> {
        let settings = self.state.config.settings.settings().clone();
        let doc_path = self.state.active_document()?.path.clone();

        if doc_path.as_os_str().is_empty() {
            tracing::warn!("Image ingest requires a saved Markdown file.");
            self.state.layout.status_message = Some((
                "Image ingest requires a saved Markdown file.".to_string(),
                crate::app_state::StatusType::Error,
            ));
            return None;
        }

        let ingest_config = &settings.ingest;
        let (dest_path, md_path) = resolve_image_ingest_paths(
            &doc_path,
            &ingest_config.image_save_directory,
            &ingest_config.image_name_format,
            extension,
            &uuid::Uuid::new_v4().to_string(),
        );

        Some((
            dest_path,
            md_path,
            ingest_config.create_directory_if_not_exists,
        ))
    }
}

fn save_ingested_image(
    dest_path: &std::path::Path,
    md_path: String,
    source_bytes: &[u8],
    create_directory: bool,
) -> Option<String> {
    if create_directory && let Err(error) = std::fs::create_dir_all(dest_path.parent().unwrap()) {
        tracing::error!("Failed to create image save directory: {}", error);
        return None;
    }
    if let Err(error) = std::fs::write(dest_path, source_bytes) {
        tracing::error!("Failed to write ingest image: {}", error);
        return None;
    }
    Some(md_path)
}

/// Pure function to calculate save destination and markdown tag path.
fn resolve_image_ingest_paths(
    doc_path: &std::path::Path,
    image_save_directory: &str,
    image_name_format: &str,
    extension: &str,
    uuid_str: &str,
) -> (std::path::PathBuf, String) {
    let base_dir = doc_path.parent().unwrap_or(doc_path);
    let save_dir = base_dir.join(image_save_directory);

    let file_name = image_name_format.replace("{uuid}", uuid_str);
    let final_name = format!("{}.{}", file_name, extension);
    let dest_path = save_dir.join(&final_name);

    let relative_asset_dir = std::path::Path::new(image_save_directory);
    let final_dest_rel = relative_asset_dir.join(&final_name);
    let md_path = final_dest_rel.to_string_lossy().replace("\\", "/");

    (dest_path, md_path)
}

#[cfg(test)]
#[path = "image_ingest_tests.rs"]
mod tests;
