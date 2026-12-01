use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StateSnapshot {
    pub(crate) ptr: u64,
    pub(crate) overflow_min: u64,
    pub(crate) capacity: u64,
    pub(crate) overflow: bool,
}
