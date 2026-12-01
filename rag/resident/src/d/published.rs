use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct Published {
    pub(crate) epoch: Epoch,
    pub(crate) table: Option<Arc<SegmentTable>>,
    pub(crate) region: Option<RegionHandle>,
}
