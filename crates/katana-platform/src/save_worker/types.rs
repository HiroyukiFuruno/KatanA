use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex};

pub(super) type SaveTask = Box<dyn FnOnce() -> anyhow::Result<()> + Send + 'static>;

pub(super) struct State {
    pub(super) pending: HashMap<String, SaveTask>,
    pub(super) order: VecDeque<String>,
    pub(super) running: bool,
    pub(super) running_keys: Vec<String>,
    pub(super) stopping: bool,
    pub(super) error: HashMap<String, String>,
    pub(super) notified_errors: HashSet<String>,
}

pub struct SaveWorker {
    pub(super) state: Arc<(Mutex<State>, Condvar)>,
    pub(super) thread: Option<std::thread::JoinHandle<()>>,
}
