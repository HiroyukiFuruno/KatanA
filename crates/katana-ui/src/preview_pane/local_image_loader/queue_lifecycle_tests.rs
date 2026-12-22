#![cfg(unix)]

use super::*;
use katana_core::system::ProcessService;
use std::sync::mpsc;
use std::time::{Duration, Instant};

mod support;
use support::{
    assert_global_queue_full, make_png, open_fifo_writer, paint_target, wait_for_scheduled_repaint,
    wait_until_watched, write_png_payload,
};

const CHILD_ENV: &str = "KATANA_IMAGE_QUEUE_LIFECYCLE_CHILD";
const SCENARIO_ENV: &str = "KATANA_IMAGE_QUEUE_LIFECYCLE_SCENARIO";
const TEST_TIMEOUT: Duration = Duration::from_secs(5);
const QUEUED_FIRST_COLOR: [u8; 4] = [40, 90, 130, u8::MAX];
const QUEUED_SECOND_COLOR: [u8; 4] = [60, 110, 150, u8::MAX];
const TARGET_COLOR: [u8; 4] = [80, 130, 170, u8::MAX];
const QUEUED_FIRST_SIZE: [u32; 2] = [2, 2];
const QUEUED_SECOND_SIZE: [u32; 2] = [3, 3];
const TARGET_SIZE: [u32; 2] = [4, 4];
const TARGET_TEXTURE_SIZE: [usize; 2] = [4, 4];

include!("queue_lifecycle_startup_tests.rs");
include!("queue_lifecycle_shutdown_tests.rs");
