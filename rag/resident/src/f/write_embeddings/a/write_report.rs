use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WriteReport {
    pub(crate) num_vectors: usize,
    pub(crate) bytes_written: usize,
    pub(crate) degenerate_count: usize,
}

#[cfg(test)]
#[path = "test/write_report.rs"]
mod tests;
