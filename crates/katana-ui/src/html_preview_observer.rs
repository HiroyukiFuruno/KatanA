use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};

pub(crate) struct HtmlPreviewObserver {
    target: PathBuf,
    _watcher: RecommendedWatcher,
    events: Receiver<notify::Result<notify::Event>>,
}

impl HtmlPreviewObserver {
    pub(crate) fn for_file(path: &Path) -> notify::Result<Self> {
        let target = path.to_path_buf();
        let watch_root = target.parent().unwrap_or_else(|| Path::new("."));
        let (tx, events) = std::sync::mpsc::channel();
        let mut watcher = RecommendedWatcher::new(watcher_event_callback(tx), Config::default())?;
        watcher.watch(watch_root, RecursiveMode::NonRecursive)?;
        Ok(Self {
            target,
            _watcher: watcher,
            events,
        })
    }

    pub(crate) fn target(&self) -> &Path {
        &self.target
    }

    pub(crate) fn has_target_change(&self) -> bool {
        let mut changed = false;
        loop {
            match self.events.try_recv() {
                Ok(Ok(event)) => {
                    changed |= event.paths.iter().any(|path| path == &self.target);
                }
                Ok(Err(error)) => {
                    tracing::warn!(target = %self.target.display(), %error, "HTML preview watcher error");
                }
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return changed,
            }
        }
    }
}

impl crate::shell::KatanaApp {
    pub(crate) fn sync_html_preview_observer(&mut self) {
        let active = self.state.active_path();
        let changing = crate::document_ui_perf::DocumentUiPerf::enabled()
            && match (active.as_deref(), self.html_preview_observer.as_ref()) {
                (Some(path), Some(observer)) => observer.target() != path,
                (Some(path), None) => katana_core::workspace::TreeEntry::path_is_html(path),
                (None, observer) => observer.is_some(),
            };
        let _timing = crate::document_ui_perf::DocumentUiPerf::begin(
            "html_observer_sync",
            active.as_deref(),
            changing,
        );
        let Some(path) = active.as_ref() else {
            self.html_preview_observer = None;
            return;
        };
        self.observe_html_preview_path(path);
    }

    pub(crate) fn observe_html_preview_path(&mut self, path: &Path) {
        if !katana_core::workspace::TreeEntry::path_is_html(path) || !path.is_file() {
            self.html_preview_observer = None;
            return;
        }
        if self
            .html_preview_observer
            .as_ref()
            .is_some_and(|observer| observer.target() == path)
        {
            return;
        }
        self.html_preview_observer =
            html_preview_observer_from_result(path, HtmlPreviewObserver::for_file(path));
    }

    pub(crate) fn poll_html_preview_observer(&mut self) {
        if !matches!(self.pending_action, crate::app_state::AppAction::None) {
            return;
        }
        let changed = self
            .html_preview_observer
            .as_ref()
            .is_some_and(HtmlPreviewObserver::has_target_change);
        if changed {
            self.pending_action = crate::app_state::AppAction::RefreshDocument { is_manual: false };
        }
    }
}

fn html_preview_observer_from_result(
    path: &Path,
    result: notify::Result<HtmlPreviewObserver>,
) -> Option<HtmlPreviewObserver> {
    match result {
        Ok(observer) => Some(observer),
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "HTML preview watcher setup failed");
            None
        }
    }
}

fn watcher_event_callback(
    sender: Sender<notify::Result<notify::Event>>,
) -> impl FnMut(notify::Result<notify::Event>) + Send + 'static {
    move |event| {
        let _ = sender.send(event);
    }
}

#[cfg(test)]
mod tests;
