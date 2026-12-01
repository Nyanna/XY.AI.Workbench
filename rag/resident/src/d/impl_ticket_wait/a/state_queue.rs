use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Item lifecycle. Transitions only forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StateQueue {
    Pending,
    Running,
    Succeeded,
    Failed,
    Abandoned,
}
