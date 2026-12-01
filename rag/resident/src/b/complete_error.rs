use crate::a::task_state::TaskState;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompleteError {
    /// State was not Claimed (carries the observed state); result unchanged.
    NotClaimed(TaskState),
}
