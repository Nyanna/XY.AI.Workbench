use crate::a::batch_id::BatchId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BatchErrorKernel {
    UnknownBatch(BatchId),
    InvalidSpec(String),
    /// A run is already in flight.
    Busy,
    /// No unused range is assigned.
    NeedsRanges,
    /// The batch already produced its complete result.
    AlreadyFinished,
    Executor(String),
}
