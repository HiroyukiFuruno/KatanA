use std::io::Read;

use super::{
    BinaryDocumentFormat, enforce_remote_size, file_url, opened_file_capacity, read_bounded,
    read_bounded_with_limit, read_limited, revision, source_buffer,
};

struct FailingReader;

impl Read for FailingReader {
    fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("deterministic read failure"))
    }
}

include!("source_io_read_contract_tests.rs");
include!("source_io_failure_contract_tests.rs");
