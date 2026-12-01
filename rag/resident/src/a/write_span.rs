use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Writable span granted up front; `offset` is an absolute arena offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct WriteSpan {
    pub(crate) offset: u64,
    pub(crate) len: u64,
}
