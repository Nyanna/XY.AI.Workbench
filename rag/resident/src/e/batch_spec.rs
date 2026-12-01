use crate::b::region_handle::RegionHandle;
use crate::d::segment_desc::SegmentDesc;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::option::Option;
use std::time::Duration;
use std::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BatchSpec {
    pub(crate) segments: Vec<SegmentDesc>,
    pub(crate) query_count: u32,
    pub(crate) params: Option<RegionHandle>,
    pub(crate) time_budget: Duration,
}
