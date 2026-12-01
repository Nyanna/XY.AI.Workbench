use crate::a::queue_error::QueueError;
use std::cmp::PartialEq;

/// Error of `push`; hands the rejected element back.
#[derive(Debug, PartialEq)]
pub(crate) struct PushError<T> {
    pub(crate) item: T,
    pub(crate) error: QueueError,
}
