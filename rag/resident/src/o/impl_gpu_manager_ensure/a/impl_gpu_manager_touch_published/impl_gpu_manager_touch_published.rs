use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::m::gpu_manager::GpuManager;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::a::segment_id::SegmentId;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::iter::Iterator;
use std::time::Instant;
use std::vec::Vec;

impl GpuManager {
    pub(crate) fn touch_published(&self, now: Instant) {
        let ids: Vec<u64> = lock(&self.inner.state)
            .records
            .iter()
            .map(|r| r.id.0)
            .collect();
        let eviction = self.inner.services.eviction();
        for id in ids {
            eviction.touch(EvictKey(id), now);
        }
    }
}
