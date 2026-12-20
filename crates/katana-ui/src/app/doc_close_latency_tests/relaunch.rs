use super::{INITIAL_HARNESS_FRAME_STEPS, fixtures, make_harness, open_fixture};
use crate::app::action::ActionOps;
use crate::app_state::AppAction;
use katana_core::system::ProcessService;
use katana_core::update::UpdatePreparation;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CHILD: &str = "KATANA_OFFICE_RELAUNCH_TEST_ROOT";
const FAILURE: &str = "KATANA_OFFICE_RELAUNCH_FAIL";
const MARKER: &str = "KATANA_OFFICE_RELAUNCH_STARTED";
const HELPER_LIMIT: Duration = Duration::from_secs(15);

#[test]
fn relaunch_removes_conversions_only_after_successful_spawn() {
    if let Some(root) = std::env::var_os(CHILD) {
        exercise_relaunch(Path::new(&root), std::env::var_os(FAILURE).is_some());
        return;
    }
    let _guard = crate::test_render_env::RenderEnvLock::lock();
    for failure in [true, false] {
        let root = tempfile::tempdir().expect("isolated relaunch");
        run_child(root.path(), failure);
        assert!(root.path().join("converted").is_file());
        if failure {
            assert!(root.path().join("kept-open").is_file());
        } else {
            wait_for_helper(&root.path().join("started"));
            assert!(
                cache_directories(root.path()).is_empty(),
                "conversion survived exit"
            );
        }
    }
}

fn run_child(root: &Path, failure: bool) {
    let exe = std::env::current_exe().unwrap();
    let mut command = ProcessService::create_command(exe.to_str().unwrap());
    command.args(["--exact", "app::doc_close_latency_tests::relaunch::relaunch_removes_conversions_only_after_successful_spawn", "--nocapture"])
        .env(CHILD, root)
        .env(MARKER, root.join("started"))
        .env("KATANA_CONFIG_DIR", root)
        .env("TMPDIR", root)
        .env("TMP", root)
        .env("TEMP", root);
    if failure {
        command.env(FAILURE, "1");
        #[cfg(windows)]
        command.current_dir(root).env("PATH", root);
    }
    let output = command.output().unwrap();
    assert!(output.status.success(), "{output:?}");
}

fn cache_directories(root: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .map(Result::unwrap)
        .filter(|item| {
            item.file_name()
                .to_string_lossy()
                .starts_with("katana-office-")
        })
        .map(|item| item.path())
        .collect()
}

fn exercise_relaunch(root: &Path, failure: bool) {
    let temporary = tempfile::tempdir_in(root).unwrap();
    let mut harness = make_harness(&temporary);
    for _ in 0..INITIAL_HARNESS_FRAME_STEPS {
        harness.step();
    }
    let doc = fixtures(temporary.path())
        .into_iter()
        .find(|doc| doc.kind == "pptx")
        .unwrap();
    open_fixture(&mut harness, &doc);
    let bytes = harness.state().presentation.office_cache.usage_for_test();
    assert!(bytes > 0);
    let directories = cache_directories(root);
    assert_eq!(directories.len(), 1);
    std::fs::write(root.join("converted"), bytes.to_string()).unwrap();
    harness.state_mut().pending_relaunch = Some(prepare_helper(root, failure));
    let ctx = harness.ctx.clone();
    harness
        .state_mut()
        .process_action(&ctx, AppAction::ConfirmRelaunch);
    assert!(failure, "the app must exit after starting the helper");
    assert!(harness.state().state.update.install_error.is_some());
    assert_eq!(
        harness.state().presentation.office_cache.usage_for_test(),
        bytes
    );
    assert_eq!(cache_directories(root), directories);
    assert_eq!(harness.state().tab_previews.len(), 1);
    std::fs::write(root.join("kept-open"), "ok").unwrap();
}

fn prepare_helper(root: &Path, failure: bool) -> UpdatePreparation {
    let temp_dir = tempfile::tempdir_in(root).unwrap();
    let path = temp_dir.path().join(if cfg!(windows) {
        "start.ps1"
    } else {
        "start.sh"
    });
    if !failure {
        write_helper(&path);
    }
    UpdatePreparation {
        app_bundle_path: temp_dir.path().join("application"),
        script_path: path,
        temp_dir,
    }
}

#[cfg(unix)]
fn write_helper(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    const OWNER_ONLY: u32 = 0o700;
    std::fs::write(
        path,
        "#!/bin/sh\nprintf ready > \"$KATANA_OFFICE_RELAUNCH_STARTED\"\n",
    )
    .unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(OWNER_ONLY)).unwrap();
}

#[cfg(windows)]
fn write_helper(path: &Path) {
    std::fs::write(
        path,
        "[System.IO.File]::WriteAllText($env:KATANA_OFFICE_RELAUNCH_STARTED, 'ready')",
    )
    .unwrap();
}

fn wait_for_helper(marker: &Path) {
    let deadline = Instant::now() + HELPER_LIMIT;
    while std::fs::read_to_string(marker).ok().as_deref() != Some("ready") {
        assert!(Instant::now() < deadline, "helper did not start");
        std::thread::yield_now();
    }
}
