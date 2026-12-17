use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;
use std::option::Option;

#[derive(Clone, Copy, Debug, Default)]
pub struct IndexProgress {
    /// Number of candidate paths once discovery is complete.
    pub files_total: Option<usize>,
    /// Candidates examined, including those that yielded no chunks.
    pub files_prepared: usize,
    pub chunks_prepared: usize,
    /// Confirmed overlay writes, not yet persisted.
    pub chunks_written: usize,
    /// Total source bytes after discovery, adjusted as candidates are examined.
    pub bytes_total: Option<u64>,
    /// Source bytes accounted for by confirmed writes, excluding chunk overlap.
    pub bytes_processed: u64,
}
