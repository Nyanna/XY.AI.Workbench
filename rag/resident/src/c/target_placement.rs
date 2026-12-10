use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::marker::Copy;

#[derive(Clone, Copy)]
pub(crate) enum TargetPlacement {
    Published(SegmentId),
    Unpublished(RegionHandle),
}
