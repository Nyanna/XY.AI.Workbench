use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Aligned segment inside an allocator region (which includes the slack).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Segment {
    pub(crate) region: RegionHandle,
    /// Absolute, aligned arena offset (>= `region.offset()`).
    pub(crate) offset: u64,
    /// Usable length: requested length rounded up to the alignment.
    pub(crate) len: u64,
}
