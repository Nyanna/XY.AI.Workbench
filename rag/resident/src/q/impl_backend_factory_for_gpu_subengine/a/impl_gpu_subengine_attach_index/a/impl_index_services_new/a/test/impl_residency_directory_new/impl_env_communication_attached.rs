use crate::l::communication_slot::CommunicationSlot;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use std::clone::Clone;

impl EnvCommunication {
    pub(crate) fn attached(generations: usize) -> EnvCommunication {
        let mut env = EnvCommunication::new(generations);
        env.slot.attach_index(env.index.clone());
        env
    }
}
