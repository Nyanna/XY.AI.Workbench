use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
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
