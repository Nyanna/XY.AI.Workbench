use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TransferReport {
    pub(crate) bytes: u64,
    pub(crate) segments: usize,
    /// Finished entries, removed ones included.
    pub(crate) entries_done: usize,
}
