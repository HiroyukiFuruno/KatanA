use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

type Pending = Arc<Mutex<HashMap<PathBuf, Change>>>;

struct Change {
    mode: Option<RecursiveMode>,
    reply: Option<mpsc::Sender<notify::Result<()>>>,
}

pub(super) struct FileStream {
    pending: Pending,
    wake: Option<mpsc::SyncSender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl FileStream {
    pub(super) fn new(watcher: RecommendedWatcher) -> notify::Result<Self> {
        let (mut stream, receiver) = Self::queue();
        let pending = Arc::clone(&stream.pending);
        stream.worker = Some(
            thread::Builder::new()
                .name("katana-image-fsevents".into())
                .spawn(move || run(watcher, pending, receiver))?,
        );
        Ok(stream)
    }

    pub(super) fn queue() -> (Self, mpsc::Receiver<()>) {
        let (wake, receiver) = mpsc::sync_channel(1);
        let stream = Self {
            pending: Pending::default(),
            wake: Some(wake),
            worker: None,
        };
        (stream, receiver)
    }

    pub(super) fn change(
        &mut self,
        path: &Path,
        mode: Option<RecursiveMode>,
        deferred: bool,
    ) -> notify::Result<()> {
        /* WHY: FSEvents の再構成中も同一パスの履歴は蓄積せず、最新の希望状態だけを残す。
        同期要求は応答を受け取るまで呼び出し元が次の変更を投入しない。 */
        let (reply, result) = (!deferred).then(mpsc::channel).unzip();
        self.pending
            .lock()
            .expect("stream changes")
            .insert(path.to_owned(), Change { mode, reply });
        let wake = self.wake.as_ref().expect("live stream");
        if let Err(mpsc::TrySendError::Disconnected(())) = wake.try_send(()) {
            return Err(unavailable());
        }
        if let Some(result) = result {
            result.recv().map_err(|_| unavailable())??;
        }
        Ok(())
    }
}

fn unavailable() -> notify::Error {
    notify::Error::generic("image event stream disconnected")
}

fn run(mut watcher: RecommendedWatcher, pending: Pending, receiver: mpsc::Receiver<()>) {
    while receiver.recv().is_ok() {
        /* WHY: OS 呼び出し中は登録側のロックを保持しない。 */
        let batch = std::mem::take(&mut *pending.lock().expect("stream changes"));
        for (path, change) in batch {
            change.apply(&mut watcher, &path);
        }
    }
}

impl Change {
    fn apply(self, watcher: &mut RecommendedWatcher, path: &Path) {
        let result = match self.mode {
            Some(mode) => watcher.watch(path, mode),
            None => watcher.unwatch(path),
        };
        if let Some(reply) = self.reply {
            let _ = reply.send(result);
        } else if let Err(error) = result {
            tracing::warn!(%error, ?path, "supplementary image event stream update failed");
        }
    }
}

impl Drop for FileStream {
    fn drop(&mut self) {
        drop(self.wake.take());
        if self
            .worker
            .take()
            .is_some_and(|worker| worker.join().is_err())
        {
            tracing::error!("image event stream worker panicked");
        }
    }
}

#[cfg(test)]
#[path = "file_stream_tests.rs"]
mod tests;
