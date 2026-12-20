use nix::sys::event::{EvFlags, EventFilter, FilterFlag, KEvent, Kqueue};
use notify::event::{ModifyKind, RemoveKind, RenameMode};
use notify::{Event, EventKind};
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::{fs::OpenOptionsExt, net::UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Paths = Arc<Mutex<HashMap<isize, PathBuf>>>;

#[cfg(test)]
#[path = "vnode_tests.rs"]
mod tests;

pub(super) struct DirectoryEvents {
    queue: Arc<Kqueue>,
    paths: Paths,
    files: HashMap<PathBuf, (File, isize)>,
    next_id: isize,
    stop: Option<UnixStream>,
    worker: Option<JoinHandle<()>>,
}

impl DirectoryEvents {
    pub(super) fn new(
        send: impl FnMut(notify::Result<Event>) + Send + 'static,
    ) -> io::Result<Self> {
        let queue = Arc::new(Kqueue::new()?);
        let paths = Paths::default();
        let (stop, wake) = UnixStream::pair()?;
        let events = Arc::clone(&queue);
        let watched = Arc::clone(&paths);
        let shutdown = subscription(&wake, EventFilter::EVFILT_READ, FilterFlag::empty(), 0);
        queue.kevent(&[shutdown], &mut [], None)?;
        let worker = thread::Builder::new()
            .name("katana-directory-events".into())
            .spawn(move || {
                let _wake = wake;
                dispatch(&events, &watched, shutdown, send);
            })?;
        Ok(Self {
            queue,
            paths,
            files: HashMap::new(),
            next_id: 1,
            stop: Some(stop),
            worker: Some(worker),
        })
    }

    pub(super) fn add(&mut self, path: &Path) -> io::Result<()> {
        /* WHY: FSEvents の遅延中も対象ディレクトリ自身の移動を拾う。子の列挙は不要。 */
        let file = File::options()
            .read(true)
            .custom_flags(libc::O_EVTONLY | libc::O_DIRECTORY)
            .open(path)?;
        let id = self.next_id;
        self.next_id = id
            .checked_add(1)
            .ok_or_else(|| io::Error::other("watch id limit"))?;
        let flags = FilterFlag::NOTE_RENAME | FilterFlag::NOTE_DELETE;
        let sub = subscription(&file, EventFilter::EVFILT_VNODE, flags, id);
        /* WHY: fd の再利用や再登録前の遅延イベントを新しいパスに振り向けない。 */
        let mut paths = self.paths.lock().expect("directory paths");
        self.queue.kevent(&[sub], &mut [], None)?;
        if let Some((_, old)) = self.files.insert(path.to_owned(), (file, id)) {
            paths.remove(&old);
        }
        paths.insert(id, path.to_owned());
        Ok(())
    }

    pub(super) fn remove(&mut self, path: &Path) {
        if let Some((_file, id)) = self.files.remove(path) {
            self.paths.lock().expect("directory paths").remove(&id);
        }
    }
}

fn subscription(fd: &impl AsRawFd, filter: EventFilter, flags: FilterFlag, id: isize) -> KEvent {
    KEvent::new(
        fd.as_raw_fd() as usize,
        filter,
        EvFlags::EV_ADD | EvFlags::EV_CLEAR,
        flags,
        0,
        id,
    )
}

fn dispatch(
    queue: &Kqueue,
    paths: &Paths,
    initial: KEvent,
    mut send: impl FnMut(notify::Result<Event>),
) {
    let mut events = [initial];
    loop {
        match queue.kevent(&[], &mut events, None) {
            Err(nix::errno::Errno::EINTR) | Ok(0) => continue,
            Err(error) => {
                send(Err(notify::Error::io(error.into())));
                return;
            }
            Ok(_) => {}
        }
        let event = &events[0];
        if event.udata() == 0 {
            return;
        }
        if let Some(loss) = directory_loss(paths, event) {
            send(Ok(loss));
        }
    }
}

fn directory_loss(paths: &Paths, event: &KEvent) -> Option<Event> {
    let kind = if event.fflags().contains(FilterFlag::NOTE_DELETE) {
        EventKind::Remove(RemoveKind::Folder)
    } else if event.fflags().contains(FilterFlag::NOTE_RENAME) {
        EventKind::Modify(ModifyKind::Name(RenameMode::From))
    } else {
        return None;
    };
    let path = paths
        .lock()
        .expect("directory paths")
        .remove(&event.udata())?;
    Some(Event::new(kind).add_path(path))
}

impl Drop for DirectoryEvents {
    fn drop(&mut self) {
        /* WHY: 読み取り待ちを EOF で解除し、監視先を破棄する前にスレッドを回収する。 */
        drop(self.stop.take());
        if self
            .worker
            .take()
            .is_some_and(|worker| worker.join().is_err())
        {
            tracing::error!("directory event worker panicked");
        }
    }
}
