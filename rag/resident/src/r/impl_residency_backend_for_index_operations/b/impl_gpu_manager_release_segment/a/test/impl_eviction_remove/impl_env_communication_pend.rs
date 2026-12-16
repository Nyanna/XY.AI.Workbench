use crate::a::entry_id::EntryId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_updates::MockUpdates;

impl EnvCommunication {
    pub(crate) fn pend(&self, entry_id: u64) {
        self.updates.lock().unwrap().pending.insert(EntryId(entry_id));
    }
}
