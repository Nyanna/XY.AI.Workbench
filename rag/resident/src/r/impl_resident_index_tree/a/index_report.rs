use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::time::Duration;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct IndexReport {
    /// File candidates, including those skipped; pruned subtrees are not visited.
    pub(crate) files_seen: usize,
    pub(crate) files_indexed: usize,
    pub(crate) files_skipped: usize,
    pub(crate) chunks: usize,
    /// Confirmed overlay writes, including replacements; not a persistence count.
    pub(crate) entries_written: usize,
    pub(crate) elapsed: Duration,
}
