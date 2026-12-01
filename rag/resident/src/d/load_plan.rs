use crate::c::entry_set::EntrySet;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LoadPlan {
    /// Whole segments, ascending and duplicate-free; `bytes` is the sum of segment sizes.
    Segments { segments: Vec<u64>, bytes: u64 },
    /// Individual entries, ascending, sent together; `bytes` is the sum of entry sizes.
    Gather { entries: Vec<u64>, bytes: u64 },
    /// Direct mapping without a copy; `bytes` is the sum of entry sizes.
    DirectMap { entries: EntrySet, bytes: u64 },
}
