use super::directory_recovery::DirectoryRecovery;
use super::*;

const EVENT_CAPACITY: usize = 256;
const REQUEST_POLL_INTERVAL: Duration = Duration::from_millis(25);

pub(super) fn run(request_rx: mpsc::Receiver<WatchCommand>) {
    let (event_tx, event_rx) = mpsc::sync_channel(EVENT_CAPACITY);
    let event_overflow = Arc::new(AtomicBool::new(false));
    let callback_overflow = Arc::clone(&event_overflow);
    #[cfg(windows)]
    let content =
        match content_watch::ContentWatch::new(event_tx.clone(), Arc::clone(&event_overflow)) {
            Ok(content) => content,
            Err(error) => return run_without_watcher(request_rx, error.to_string()),
        };
    let watcher = Backend::create(move |event| {
        if event_tx.try_send(event).is_err() {
            callback_overflow.store(true, Ordering::Release);
        }
    });
    let watcher = match watcher {
        Ok(watcher) => watcher,
        Err(error) => {
            run_without_watcher(request_rx, error.to_string());
            return;
        }
    };
    run_watcher_loop(
        request_rx,
        event_rx,
        event_overflow,
        watcher,
        #[cfg(windows)]
        content,
    );
}

fn run_watcher_loop(
    request_rx: mpsc::Receiver<WatchCommand>,
    event_rx: mpsc::Receiver<notify::Result<notify::Event>>,
    event_overflow: Arc<AtomicBool>,
    mut watcher: ImageWatcher,
    #[cfg(windows)] mut content: content_watch::ContentWatch,
) {
    let mut watched_dirs = HashSet::new();
    let mut targets = Targets::new();
    loop {
        drain_requests(
            &request_rx,
            &mut watcher,
            &mut watched_dirs,
            &mut targets,
            #[cfg(windows)]
            &mut content,
        );
        #[cfg(windows)]
        content.sync(&watched_dirs, &targets);
        report_overflow(&event_overflow, &targets);
        match event_rx.recv_timeout(REQUEST_POLL_INTERVAL) {
            Ok(event) => DirectoryRecovery::process_event(
                event,
                &mut watcher,
                &mut watched_dirs,
                &mut targets,
            ),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
        retain_live_targets(&mut watcher, &mut watched_dirs, &mut targets);
        #[cfg(windows)]
        content.sync(&watched_dirs, &targets);
    }
}

fn report_overflow(overflow: &AtomicBool, targets: &Targets) {
    if overflow.swap(false, Ordering::AcqRel) {
        notify_overflow(targets);
    }
}
