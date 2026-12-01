use crate::a::device_addr::DeviceAddr;
use crate::c::segment_layout::SegmentLayout;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SegmentDesc {
    pub(crate) base: DeviceAddr,
    pub(crate) entries: u64,
    pub(crate) layout: SegmentLayout,
}
