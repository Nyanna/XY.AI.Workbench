use crate::l::communication_slot::CommunicationSlot;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::flaky_index::FlakyIndex;
use std::clone::Clone;

impl EnvCommunication {
    pub(crate) fn attached(generations: usize) -> EnvCommunication {
        let mut env = EnvCommunication::new(generations);
        env.slot.attach_index(env.index.clone());
        env
    }
}
