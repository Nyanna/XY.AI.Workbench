use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::b::push_error::PushError;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::c::write_producer::WriteProducer;

impl EnvCommunication {
    pub(crate) fn push_write(&mut self, entry_id: u64, seg: u64, slot: u32) {
        let w = EmbeddingWrite {
            entry: EntryId(entry_id),
            segment: SegmentId(seg),
            slot: SlotKernel(slot),
        };
        assert!(self.writes.push(w).is_ok());
    }
}
