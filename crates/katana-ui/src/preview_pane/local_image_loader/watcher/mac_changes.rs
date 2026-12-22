use super::{Targets, events};
use notify::EventKind;
use std::collections::{HashMap, HashSet};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const CHECK_INTERVAL: Duration = Duration::from_secs(1);

#[derive(PartialEq, Eq)]
struct Stamp {
    device: u64,
    inode: u64,
    changed: (i64, i64),
    modified: (i64, i64),
    size: u64,
}

type Observation = Result<Stamp, std::io::ErrorKind>;
type Received = Result<notify::Result<notify::Event>, std::sync::mpsc::RecvTimeoutError>;

impl Stamp {
    fn read(path: &Path) -> Observation {
        /* WHY: サイズと更新時刻を保持する上書きは変更時刻、置き換えは inode で区別する。 */
        let meta = path.metadata().map_err(|error| error.kind())?;
        Ok(Self {
            device: meta.dev(),
            inode: meta.ino(),
            changed: (meta.ctime(), meta.ctime_nsec()),
            modified: (meta.mtime(), meta.mtime_nsec()),
            size: meta.len(),
        })
    }
}

pub(super) struct ImageChanges {
    observed: HashMap<PathBuf, Observation>,
    next: Instant,
}

impl super::ImageWatcher {
    pub(super) fn check_content(
        &mut self,
        received: Received,
        directories: &HashSet<PathBuf>,
        targets: &mut Targets,
    ) -> Received {
        self.changes
            .as_mut()
            .expect("image scan")
            .check(received, directories, targets)
    }
}

impl ImageChanges {
    pub(super) fn new() -> Self {
        Self {
            observed: HashMap::new(),
            next: Instant::now() + CHECK_INTERVAL,
        }
    }

    pub(super) fn observe(&mut self, path: &Path) {
        /* WHY: 登録成功を伝えた直後の書き込みも拾うため、登録前に基準を取る。 */
        self.observed
            .entry(path.to_owned())
            .or_insert_with_key(|path| Stamp::read(path));
    }

    pub(super) fn check(
        &mut self,
        mut received: Received,
        directories: &HashSet<PathBuf>,
        targets: &mut Targets,
    ) -> Received {
        if let Some(event) = received.as_mut().ok().and_then(|item| item.as_mut().ok()) {
            self.record_event(event);
        }
        if Instant::now() >= self.next {
            self.scan(directories, targets);
            self.next = Instant::now() + CHECK_INTERVAL;
        }
        received
    }

    fn record_event(&mut self, event: &mut notify::Event) {
        if event.need_rescan()
            || event.paths.len() != 1
            || !matches!(
                event.kind,
                EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_)
            )
        {
            return;
        }
        let path = &event.paths[0];
        let Some(previous) = self.observed.get_mut(path) else {
            return;
        };
        let current = Stamp::read(path);
        /* WHY: 遅延した作成通知で別画像のキャッシュを捨てない。秒精度の媒体や取得失敗時は通知を優先する。 */
        if current.as_ref().is_ok_and(|stamp| stamp.changed.1 != 0) && current == *previous {
            event.paths.clear();
        }
        *previous = current;
    }

    fn scan(&mut self, directories: &HashSet<PathBuf>, targets: &mut Targets) {
        let mut changed = Vec::new();
        self.observed.retain(|path, previous| {
            if !targets.contains_key(path)
                || !path.parent().is_some_and(|p| directories.contains(p))
            {
                return false;
            }
            let current = Stamp::read(path);
            if current != *previous {
                *previous = current;
                changed.push(path.clone());
            }
            true
        });
        events::notify_targets(
            EventKind::Modify(notify::event::ModifyKind::Any),
            &changed,
            targets,
        );
    }
}

#[cfg(test)]
mod tests;
