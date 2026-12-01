use crate::b::allocator_error::AllocatorError;
use crate::a::epoch::Epoch;
use crate::a::reader_id::ReaderId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TableSwapError {
    StaleMapping { expected: Epoch, got: Epoch },
    Allocation(AllocatorError),
    /// Error reported by the `TableSink`.
    Write(String),
    /// Nothing has been published yet.
    NoTable,
    UnknownReader(ReaderId),
    EpochAhead { reported: Epoch, published: Epoch },
    Decode(String),
}

#[cfg(test)]
#[path = "test/table_swap_error.rs"]
mod tests;
