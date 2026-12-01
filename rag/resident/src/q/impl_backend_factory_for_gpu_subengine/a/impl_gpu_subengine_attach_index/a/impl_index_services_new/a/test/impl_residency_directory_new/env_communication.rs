use crate::l::communication_slot::CommunicationSlot;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::dir_communication::DirCommunication;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::flaky_index::FlakyIndex;
use crate::c::hit_producer::HitProducer;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::log_communication::LogCommunication;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::mock_readback::MockReadback;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::mock_updates::MockUpdates;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::write_producer::WriteProducer;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct EnvCommunication {
    pub(crate) slot: CommunicationSlot,
    pub(crate) writes: WriteProducer,
    pub(crate) hits: HitProducer,
    pub(crate) dir: Arc<DirCommunication>,
    pub(crate) updates: Arc<Mutex<MockUpdates>>,
    pub(crate) residency: Arc<Mutex<ResidencyDirectory>>,
    pub(crate) readback: Arc<MockReadback>,
    pub(crate) index: Arc<FlakyIndex>,
    pub(crate) manifests: Vec<Arc<Manifest>>,
    pub(crate) log: LogCommunication,
}
