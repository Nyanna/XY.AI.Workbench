use crate::a::task_state::TaskState;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClaimErrorTask {
    /// Task was not Enqueued; carries the observed state.
    NotEnqueued(TaskState),
    /// Task was cancelled.
    Cancelled,
    /// Payload compartment was locked at the moment of the attempt; state unchanged.
    Busy,
}
