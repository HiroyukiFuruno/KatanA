use super::*;
use katana_core::workspace::TreeEntry;
pub(super) fn workspace_inputs(
    harness: &Harness<'_, crate::shell::KatanaApp>,
    selected_image: &Path,
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let workspace = harness
        .state()
        .state
        .workspace
        .data
        .as_ref()
        .expect("loaded workspace");
    let (mut documents, mut images) = collect_inputs(&workspace.tree);
    documents.sort_by_key(|path| {
        (
            office_order(path).unwrap_or(0),
            std::fs::metadata(path).expect("input metadata").len(),
            path.clone(),
        )
    });
    images.sort_by_key(|path| (path != selected_image, path.clone()));
    assert_eq!(
        documents.len(),
        7,
        "expected six Office inputs and one HTML"
    );
    assert_eq!(images.len(), 6, "expected all six supplied PNG inputs");
    assert!(images.iter().any(|path| path == selected_image));
    (documents, images)
}

fn collect_inputs(tree: &[TreeEntry]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut documents = Vec::new();
    let mut images = Vec::new();
    for entry in tree {
        let TreeEntry::File { path } = entry else {
            continue;
        };
        if entry.is_html() || office_order(path).is_some() {
            documents.push(path.clone());
        } else if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
        {
            images.push(path.clone());
        }
    }

    (documents, images)
}
fn office_order(path: &Path) -> Option<u8> {
    let extension = path.extension()?;
    if extension.eq_ignore_ascii_case("pptx") {
        Some(1)
    } else if extension.eq_ignore_ascii_case("xlsx") {
        Some(2)
    } else {
        None
    }
}

pub(super) fn open_background_inputs(
    harness: &mut Harness<'_, crate::shell::KatanaApp>,
    documents: &[PathBuf],
) {
    for path in documents {
        eprintln!(
            "png_explorer_mixed_stage stage=open_input path={}",
            path.display()
        );
        harness
            .state_mut()
            .handle_select_document(path.clone(), true);
        /* WHY: 最初の描画完了は待たず、各形式の実surface開始まで進めて全タブを保持する。 */
        on_demand::initialize_preview(harness, path);

        log_background_input(harness, path);
    }
    assert_eq!(
        harness.state().state.document.open_documents.len(),
        documents.len()
    );
}

fn log_background_input(harness: &Harness<'_, crate::shell::KatanaApp>, path: &Path) {
    let pane = &harness
        .state()
        .tab_previews
        .iter()
        .find(|preview| preview.path == path)
        .expect("opened preview")
        .pane;
    eprintln!(
        "png_explorer_mixed_opened path={} intake={} surface={} document_frame={:?} html_frame={:?} failure={:?} lifecycle={:?}",
        path.display(),
        pane.document_intake.is_some(),
        pane.document_surface.is_some(),
        pane.document_frame_state_for_test(),
        pane.html_browser_frame_generation(),
        pane.document_failure_for_test(),
        harness.state().document_lifecycle_resources_for_test()
    );
}
