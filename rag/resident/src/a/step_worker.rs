use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Result of one work attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepWorker {
    Worked,
    Idle,
}
