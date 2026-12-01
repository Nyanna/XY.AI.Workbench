use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReplacementBudget {
    pub(crate) live_bytes: u64,
    pub(crate) replacements: u32,
    pub(crate) largest_segment: u64,
}
