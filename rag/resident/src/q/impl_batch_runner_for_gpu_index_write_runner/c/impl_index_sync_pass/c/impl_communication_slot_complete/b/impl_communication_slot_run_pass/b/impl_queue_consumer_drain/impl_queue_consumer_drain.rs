use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::a::drained::Drained;
use crate::b::embedding_write::EmbeddingWrite;
use crate::b::kernel_hit::KernelHit;
use crate::a::log_target_hit::LOG_TARGETHit;
use crate::c::queue_consumer::QueueConsumer;
use crate::b::ring_rx::RingRx;
use log::debug;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

impl QueueConsumer {
    /// Takes all writes first, then the hits that were visible before the writes were taken.
    pub(crate) fn drain(&mut self) -> Drained {
        let hit_count = self.hits.depth();
        let mut writes = Vec::new();
        while let Some(w) = self.writes.pop() {
            writes.push(w);
        }
        let mut hits = Vec::with_capacity(hit_count);
        for _ in 0..hit_count {
            match self.hits.pop() {
                Some(h) => hits.push(h),
                None => break,
            }
        }
        debug!(
            target : LOG_TARGETHit, "drain writes={} hits={} write_depth={} hit_depth={}",
            writes.len(), hits.len(), self.writes.depth(), self.hits.depth()
        );
        Drained { writes, hits }
    }
}
