use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::c::segment_table::SegmentTable;
use crate::a::lock::lock;
use log::error;
use std::result::Result::Err;
use std::result::Result::Ok;

impl InnerState {
    /// Takes the region out of the table again; it is returned once the epoch is unreferenced.
    pub(crate) fn rollback_table(&self, segment: &Segment) {
        let region = segment.region;
        match self
            .publish_table(|table| {
                table.remove(&region);
            })
        {
            Ok(epoch) => lock(&self.deferred).push((*segment, epoch)),
            Err(e) => {
                log::error!("gpu_manager: table rollback failed, region kept: {e}");
            }
        }
    }
}
