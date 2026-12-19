use super::super::fixtures::{
    INITIAL_HARNESS_FRAME_STEPS, ImageHarnessProfile, make_harness_with_profile,
};
use super::fixture::ExplorerImageOps;
use super::input::LoadingFixtureInputs;
use super::on_demand;
use crate::app::DocumentOps;
use crate::app::action::ActionOps;
use egui_kittest::Harness;
use std::path::{Path, PathBuf};

#[path = "mixed_directory_tests/inputs.rs"]
mod inputs;
use inputs::{open_background_inputs, workspace_inputs};
#[test]
#[ignore = "requires explicit read-only workspace with six PNG and seven Office/HTML inputs"]
fn all_supplied_office_html_tabs_retain_six_png_on_demand_meshes() {
    run_profile(ImageHarnessProfile::Memory);
}

#[test]
#[ignore = "requires explicit read-only workspace with six PNG and seven Office/HTML inputs"]
fn all_supplied_tabs_retain_png_meshes_with_isolated_disk_cache() {
    run_profile(ImageHarnessProfile::IsolatedDisk);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires real Metal GPU and explicit read-only workspace inputs"]
fn all_supplied_tabs_retain_png_meshes_with_metal_disk_cache_60hz() {
    run_profile(ImageHarnessProfile::MetalDisk60Hz);
}

fn run_profile(profile: ImageHarnessProfile) {
    let _render_lock = crate::test_render_env::RenderEnvLock::lock();
    let (root, selected_image) = LoadingFixtureInputs::configured_workspace()
        .expect("supply KATANA_EXPLORER_WORKSPACE_ROOT and KATANA_EXPLORER_IMAGE_PATH");
    let configuration = tempfile::tempdir().expect("isolated mixed workspace settings");
    let mut harness = make_harness_with_profile(&configuration, profile);
    for _ in 0..INITIAL_HARNESS_FRAME_STEPS {
        ExplorerImageOps::step(&mut harness);
    }
    ExplorerImageOps::open_workspace(&mut harness, &root);
    let (documents, images) = workspace_inputs(&harness, &selected_image);
    open_background_inputs(&mut harness, &documents);

    open_images(&mut harness, documents.len(), &images);
    revisit_with_all_tabs(&mut harness, &documents, &images);
    measure_reset_revisits(&mut harness, &images);
    eprintln!(
        "png_explorer_mixed_stage stage=all_png_meshes_complete count={}",
        images.len()
    );
    eprintln!(
        "png_explorer_mixed_stage stage=close_start lifecycle={:?}",
        harness.state().document_lifecycle_resources_for_test()
    );
    ExplorerImageOps::close_all(&mut harness, 0, "mixed original workspace");
    eprintln!("png_explorer_mixed_stage stage=close_complete");
}

fn open_images(
    harness: &mut Harness<'_, crate::shell::KatanaApp>,
    count: usize,
    images: &[PathBuf],
) {
    for (index, image) in images.iter().enumerate() {
        let elapsed = on_demand::click_and_await_mesh(harness, image);
        assert_eq!(
            harness.state().state.document.open_documents.len(),
            count + index + 1
        );
        eprintln!(
            "png_explorer_mixed_png phase=initial_open path={} first_mesh_ms={} open_tabs={} lifecycle={:?}",
            image.display(),
            elapsed.as_secs_f64() * 1000.0,
            harness.state().state.document.open_documents.len(),
            harness.state().document_lifecycle_resources_for_test()
        );
    }
}
const RESET_REVISIT_ROUNDS: usize = 3;

fn measure_reset_revisits(harness: &mut Harness<'_, crate::shell::KatanaApp>, images: &[PathBuf]) {
    for round in 0..RESET_REVISIT_ROUNDS {
        for image in images {
            harness
                .state_mut()
                .handle_select_document(image.clone(), true);
            ExplorerImageOps::step(harness);
            let ctx = harness.ctx.clone();
            harness.state_mut().process_action(
                &ctx,
                crate::app_state::AppAction::RefreshDocument { is_manual: true },
            );
            harness
                .state()
                .tab_previews
                .iter()
                .find(|preview| preview.path == *image)
                .expect("image preview")
                .pane
                .local_image_loader
                .reset();
            let elapsed = on_demand::click_and_await_mesh(harness, image);
            eprintln!(
                "png_explorer_mixed_png phase=reset_revisit round={} path={} first_mesh_ms={}",
                round + 1,
                image.display(),
                elapsed.as_secs_f64() * 1000.0
            );
        }
    }
}

fn revisit_with_all_tabs(
    harness: &mut Harness<'_, crate::shell::KatanaApp>,
    documents: &[PathBuf],
    images: &[PathBuf],
) {
    let previous = documents.last().expect("Office tab before PNG selection");
    harness
        .state_mut()
        .handle_select_document(previous.clone(), true);
    on_demand::initialize_preview(harness, previous);
    for image in images {
        let elapsed = on_demand::click_and_await_mesh(harness, image);
        assert_eq!(
            harness.state().state.document.open_documents.len(),
            documents.len() + images.len()
        );
        eprintln!(
            "png_explorer_mixed_png phase=all_tabs_revisit path={} first_mesh_ms={} open_tabs={} lifecycle={:?}",
            image.display(),
            elapsed.as_secs_f64() * 1000.0,
            harness.state().state.document.open_documents.len(),
            harness.state().document_lifecycle_resources_for_test()
        );
    }
}
