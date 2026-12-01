use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

/// Error side of a task result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TaskError<E> {
    Cancelled,
    Failed(E),
}
