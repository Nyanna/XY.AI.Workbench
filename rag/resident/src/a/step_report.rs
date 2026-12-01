use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StepReport {
    /// Number of payloads submitted.
    pub(crate) follow_ups: usize,
    /// Result of the last `complete_operation()` of the call.
    pub(crate) task_finished: bool,
    /// The task was already cancelled: the output was not stored and `advance` was not called.
    pub(crate) discarded: bool,
}
