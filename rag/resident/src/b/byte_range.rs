use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Contiguously stored entries (range access).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ByteRange {
    pub(crate) first: EntryId,
    pub(crate) count: u64,
    pub(crate) offset: u64,
    pub(crate) len: u64,
}
