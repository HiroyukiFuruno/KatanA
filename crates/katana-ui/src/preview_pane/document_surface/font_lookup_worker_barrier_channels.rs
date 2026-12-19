use std::sync::mpsc;

pub(super) struct BarrierChannels {
    pub(super) first_started_tx: mpsc::Sender<(usize, usize)>,
    pub(super) first_started_rx: mpsc::Receiver<(usize, usize)>,
    pub(super) second_started_tx: mpsc::Sender<(usize, usize)>,
    pub(super) second_started_rx: mpsc::Receiver<(usize, usize)>,
    pub(super) release_tx: mpsc::Sender<()>,
    pub(super) release_rx: mpsc::Receiver<()>,
    pub(super) first_dropped_tx: mpsc::Sender<(usize, usize, bool)>,
    pub(super) first_dropped_rx: mpsc::Receiver<(usize, usize, bool)>,
    pub(super) second_dropped_tx: mpsc::Sender<(usize, usize, bool)>,
    pub(super) second_dropped_rx: mpsc::Receiver<(usize, usize, bool)>,
    pub(super) other_started_tx: mpsc::Sender<(usize, usize)>,
    pub(super) other_started_rx: mpsc::Receiver<(usize, usize)>,
    pub(super) other_dropped_tx: mpsc::Sender<(usize, usize, bool)>,
    pub(super) other_dropped_rx: mpsc::Receiver<(usize, usize, bool)>,
}

impl BarrierChannels {
    pub(super) fn new() -> Self {
        let (first_started_tx, first_started_rx) = mpsc::channel();
        let (second_started_tx, second_started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let (first_dropped_tx, first_dropped_rx) = mpsc::channel();
        let (second_dropped_tx, second_dropped_rx) = mpsc::channel();
        let (other_started_tx, other_started_rx) = mpsc::channel();
        let (other_dropped_tx, other_dropped_rx) = mpsc::channel();
        Self {
            first_started_tx,
            first_started_rx,
            second_started_tx,
            second_started_rx,
            release_tx,
            release_rx,
            first_dropped_tx,
            first_dropped_rx,
            second_dropped_tx,
            second_dropped_rx,
            other_started_tx,
            other_started_rx,
            other_dropped_tx,
            other_dropped_rx,
        }
    }
}
