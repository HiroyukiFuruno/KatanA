use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const OBSERVER_TIMEOUT: Duration = Duration::from_secs(15);
const POLL_INTERVAL: Duration = Duration::from_millis(50);
const VMMAP: &str = "/usr/bin/vmmap";
const HEAP: &str = "/usr/bin/heap";
const MAX_OUTPUT_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Serialize)]
struct CommandManifest<'a> {
    diagnostic_only: bool,
    output_root: String,
    step_index: usize,
    phase: &'a str,
    parent_pid: u32,
    observer_started_at_ms: u128,
    observer_finished_at_ms: u128,
    command_path: &'a str,
    args: Vec<String>,
    command_started_at_ms: u128,
    command_finished_at_ms: u128,
    exit_status: String,
    timed_out: bool,
    output_within_limit: bool,
    output_limit_exceeded: bool,
}

#[derive(Debug)]
struct CommandResult {
    status: ExitStatus,
    timed_out: bool,
    output_limit_exceeded: bool,
}

struct CommandRun<'a> {
    step_index: usize,
    phase: &'a str,
    observer_started_at_ms: u128,
    args: Vec<String>,
    path: &'a str,
    command_started_at_ms: u128,
    command_finished_at_ms: u128,
    timed_out: bool,
    status: ExitStatus,
    output_within_limit: bool,
    output_limit_exceeded: bool,
}

struct CommandSpec<'a> {
    step_index: usize,
    phase: &'a str,
    observer_started_at_ms: u128,
    path: &'a str,
    option: &'a str,
    stem: &'a str,
    name: &'a str,
}

#[derive(Debug)]
pub struct MemoryObserver {
    output_dir: PathBuf,
    parent_pid: u32,
    enabled: bool,
    sequence: u32,
}
