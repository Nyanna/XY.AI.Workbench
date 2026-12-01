use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Write cursor inside a pre-assigned region; never allocates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RangeCursor {
    pub(crate) region: RegionHandle,
    pub(crate) pos: u64,
}
