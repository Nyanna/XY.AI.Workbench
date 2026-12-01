use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SegmentStats {
    pub(crate) live_bytes: u64,
    pub(crate) live_segments: usize,
    pub(crate) largest_segment: u64,
    pub(crate) deferred_segments: usize,
    pub(crate) deferred_bytes: u64,
}
