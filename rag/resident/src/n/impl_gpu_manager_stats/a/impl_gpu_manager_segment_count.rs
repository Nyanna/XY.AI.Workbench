use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::j::state_state::StateState;
use crate::a::lock::lock;

impl GpuManager {
    pub(crate) fn segment_count(&self) -> usize {
        lock(&self.inner.state).records.len()
    }
}
