use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::a::segment_id::SegmentId;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::iter::Iterator;
use std::vec::Vec;

impl GpuManager {
    /// IDs of the published segments, ascending.
    pub(crate) fn segment_ids(&self) -> Vec<SegmentId> {
        lock(&self.inner.state).records.iter().map(|r| r.id).collect()
    }
}
