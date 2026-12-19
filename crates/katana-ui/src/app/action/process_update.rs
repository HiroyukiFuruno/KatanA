use crate::shell::*;

impl KatanaApp {
    pub(super) fn handle_action_install_update(&mut self) {
        let Some(release) = &self.state.update.available else {
            return;
        };

        /* WHY: Guard against double-execution. If the receiver channel already exists, an install
         * is already in flight — do not spawn another thread/relauncher on duplicate dispatches. */
        if self.update_install_rx.is_some() {
            return;
        }

        self.state.update.checking = true;
        self.state.update.check_error = None;
        self.state.update.install_error = None;
        self.state.update.phase =
            Some(crate::app_state::UpdatePhase::Downloading { progress: 0.0 });
        self.spawn_update_preparation(release.download_url.clone(), Self::update_target());
    }

    fn update_target() -> std::path::PathBuf {
        let exe_path = std::env::current_exe().unwrap();

        #[cfg(target_os = "macos")]
        if exe_path.to_string_lossy().contains("MacOS") {
            const MACOS_BUNDLE_LEVELS: usize = 3;
            return exe_path
                .ancestors()
                .nth(MACOS_BUNDLE_LEVELS)
                .unwrap()
                .to_path_buf();
        }
        exe_path
    }

    fn spawn_update_preparation(
        &mut self,
        download_url: String,
        target_app_path: std::path::PathBuf,
    ) {
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_install_rx = Some(rx);
        std::thread::spawn(move || {
            let tx_clone = tx.clone();
            let res = katana_core::update::UpdateInstallerOps::prepare_update(
                &download_url,
                &target_app_path,
                move |progress| {
                    let _ = tx_clone.send(UpdateInstallEvent::Progress(progress));
                },
            )
            .map_err(katana_core::update::CheckUpdateError::from_preparation_error);
            let _ = tx.send(UpdateInstallEvent::Finished(res));
        });
    }
}
