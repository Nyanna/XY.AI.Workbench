use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VramTable {
    pub(crate) segments_addr: u64,
    pub(crate) segment_count: u32,
    pub(crate) version: u64,
}
