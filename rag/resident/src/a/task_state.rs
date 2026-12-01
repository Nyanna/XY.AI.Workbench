use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Lifecycle of a task. Transitions only forward; Completed and Cancelled are final.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TaskState {
    Enqueued,
    Claimed,
    Completed,
    Cancelled,
}
