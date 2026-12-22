use crate::shell::KatanaApp;
use std::path::{Path, PathBuf};

const DRAWIO_EXTENSIONS: &[&str] = &["drawio", "drowio"];

pub(super) fn supported_extensions(app: &KatanaApp) -> Vec<String> {
    let mut extensions = app
        .state
        .config
        .settings
        .settings()
        .workspace
        .visible_extensions
        .clone();
    append_extensions(
        &mut extensions,
        katana_core::workspace::TreeEntry::image_extensions(),
    );
    append_extensions(
        &mut extensions,
        katana_core::workspace::TreeEntry::html_extensions(),
    );
    append_extensions(
        &mut extensions,
        katana_core::workspace::TreeEntry::document_extensions(),
    );
    append_extensions(&mut extensions, DRAWIO_EXTENSIONS);
    append_extensions(
        &mut extensions,
        katana_core::workspace::TreeEntry::canvas_extensions(),
    );
    extensions
}

pub(super) fn dialog_extensions(app: &KatanaApp) -> Vec<String> {
    supported_extensions(app)
        .into_iter()
        .filter(|extension| !extension.is_empty())
        .collect()
}

pub(super) fn is_openable_file(app: &KatanaApp, path: &Path) -> bool {
    path.is_file() && has_supported_extension(app, path)
}

pub(super) fn openable_files(app: &KatanaApp, paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths
        .into_iter()
        .filter(|path| is_openable_file(app, path))
        .collect()
}

fn has_supported_extension(app: &KatanaApp, path: &Path) -> bool {
    match path.extension().and_then(|it| it.to_str()) {
        Some(extension) => supported_extensions(app)
            .iter()
            .any(|supported| supported.eq_ignore_ascii_case(extension)),
        None => supported_extensions(app).iter().any(String::is_empty),
    }
}

fn append_extensions(extensions: &mut Vec<String>, additions: &[&str]) {
    for addition in additions {
        if !extensions
            .iter()
            .any(|extension| extension.eq_ignore_ascii_case(addition))
        {
            extensions.push((*addition).to_string());
        }
    }
}
