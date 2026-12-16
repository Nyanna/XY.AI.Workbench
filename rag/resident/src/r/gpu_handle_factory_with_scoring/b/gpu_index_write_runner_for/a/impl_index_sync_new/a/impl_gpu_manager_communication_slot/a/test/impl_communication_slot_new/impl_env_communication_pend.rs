use crate::a::entry_id::EntryId;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_updates::MockUpdates;

impl EnvCommunication {
    pub(crate) fn pend(&self, entry_id: u64) {
        self.updates.lock().unwrap().pending.insert(EntryId(entry_id));
    }
}
