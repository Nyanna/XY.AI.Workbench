use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Counters {
    pub(crate) measured: usize,
    pub(crate) stable: usize,
    pub(crate) unstable: usize,
    pub(crate) dominated: usize,
    pub(crate) discarded: usize,
    pub(crate) skipped: usize,
    pub(crate) attempts: usize,
    pub(crate) interruptions: usize,
}
