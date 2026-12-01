use crate::b::event_error::EventError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DoorbellError {
    /// Device error from the batch event, passed on unchanged.
    Event(EventError),
    /// `completed < acked` (protocol violation).
    Inconsistent { completed: u64, acked: u64 },
}

#[cfg(test)]
#[path = "test/doorbell_error.rs"]
mod tests;
