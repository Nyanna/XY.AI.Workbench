use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::a::tier_eviction::TierEviction;
use std::clone::Clone;
use std::marker::Copy;

#[derive(Clone, Copy, Debug)]
pub(crate) struct TrackSpec {
    pub(crate) tier: TierEviction,
    pub(crate) segment: SegmentId,
    pub(crate) region: RegionHandle,
    pub(crate) size: u64,
    pub(crate) reload_cost: f64,
    pub(crate) summary: bool,
}
