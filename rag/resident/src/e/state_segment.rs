use crate::c::deferred_segment::DeferredSegment;
use crate::b::region_handle::RegionHandle;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use std::collections::HashMap;
use std::default::Default;
use std::option::Option;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct StateSegment {
    pub(crate) live: HashMap<RegionHandle, Segment>,
    pub(crate) deferred: Vec<DeferredSegment>,
    pub(crate) replacement: Option<ReplacementInfo>,
}
