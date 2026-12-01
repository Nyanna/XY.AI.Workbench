use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReconcileSummary {
    pub(crate) removed: u64,
    pub(crate) reloaded: u64,
    pub(crate) current: usize,
}
