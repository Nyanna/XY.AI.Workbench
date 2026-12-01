use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SegmentLayout {
    /// Bytes per entry.
    Fixed { stride: u64 },
    /// Table of `entries + 1` non-decreasing `u64` offsets relative to `base`, stored in this region.
    Variable { offsets: RegionHandle },
}
