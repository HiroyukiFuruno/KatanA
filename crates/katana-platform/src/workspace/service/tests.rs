use super::*;
use crate::workspace::repository::{GlobalWorkspaceRepository, InMemoryWorkspaceRepository};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};

struct PanickingKey;

impl Into<String> for PanickingKey {
    fn into(self) -> String {
        panic!("intentional key conversion panic");
    }
}

struct ControlledRepository {
    state: Mutex<GlobalWorkspaceState>,
    load_started: Sender<()>,
    load_gate: Mutex<Option<Receiver<()>>>,
    load_count: AtomicUsize,
    save_started: Sender<usize>,
    save_gate: Mutex<Option<Receiver<()>>>,
    save_count: AtomicUsize,
}

impl ControlledRepository {
    fn new(
        state: GlobalWorkspaceState,
        load_started: Sender<()>,
        load_gate: Receiver<()>,
        save_started: Sender<usize>,
        save_gate: Receiver<()>,
    ) -> Self {
        Self {
            state: Mutex::new(state),
            load_started,
            load_gate: Mutex::new(Some(load_gate)),
            load_count: AtomicUsize::new(0),
            save_started,
            save_gate: Mutex::new(Some(save_gate)),
            save_count: AtomicUsize::new(0),
        }
    }
}

impl GlobalWorkspaceRepository for ControlledRepository {
    fn load(&self) -> GlobalWorkspaceState {
        let count = self.load_count.fetch_add(1, Ordering::Relaxed);
        if count > 0
            && let Some(gate) = self.load_gate.lock().unwrap().take()
        {
            self.load_started.send(()).unwrap();
            gate.recv().unwrap();
        }
        self.state.lock().unwrap().clone()
    }

    fn save(&self, state: &GlobalWorkspaceState) -> anyhow::Result<()> {
        let count = self.save_count.fetch_add(1, Ordering::Relaxed);
        self.save_started.send(count).unwrap();
        if let Some(gate) = self.save_gate.lock().unwrap().take() {
            gate.recv().unwrap();
            if count == 0 {
                return Err(anyhow::anyhow!("controlled save failure"));
            }
        }
        *self.state.lock().unwrap() = state.clone();
        Ok(())
    }
}

mod persistence;
mod recovery;
