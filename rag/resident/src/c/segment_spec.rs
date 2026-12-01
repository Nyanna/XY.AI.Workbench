use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SegmentSpec {
    pub(crate) id: SegmentId,
    pub(crate) generation: Generation,
    pub(crate) region: RegionHandle,
    pub(crate) start: Addr,
    pub(crate) slot_count: u32,
    pub(crate) slot_stride: u32,
    pub(crate) bytes: u64,
}
