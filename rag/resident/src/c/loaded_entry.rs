use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoadedEntry {
    pub(crate) stamp: Stamp,
    pub(crate) payload: PayloadIndex,
    pub(crate) retries: u32,
}
