use crate::l::communication_slot::CommunicationSlot;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::flaky_index::FlakyIndex;
use std::clone::Clone;

impl EnvCommunication {
    pub(crate) fn attached(generations: usize) -> EnvCommunication {
        let mut env = EnvCommunication::new(generations);
        env.slot.attach_index(env.index.clone());
        env
    }
}
