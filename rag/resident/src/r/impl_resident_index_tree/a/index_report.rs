use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::time::Duration;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexReport {
    /// File candidates, including those skipped; pruned subtrees are not visited.
    pub files_seen: usize,
    pub files_indexed: usize,
    pub files_skipped: usize,
    pub chunks: usize,
    /// Confirmed overlay writes, including replacements; not a persistence count.
    pub entries_written: usize,
    pub elapsed: Duration,
}
