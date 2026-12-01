use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveOutcome {
    Unchanged,
    Written { rows: u64, row_groups: usize },
}

#[cfg(test)]
#[path = "test/save_outcome.rs"]
mod tests;
