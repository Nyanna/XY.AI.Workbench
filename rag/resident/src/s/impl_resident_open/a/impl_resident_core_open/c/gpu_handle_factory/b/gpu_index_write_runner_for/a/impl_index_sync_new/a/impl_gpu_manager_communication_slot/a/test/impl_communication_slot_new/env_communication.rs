use crate::l::communication_slot::CommunicationSlot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::dir_communication::DirCommunication;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::flaky_index::FlakyIndex;
use crate::c::hit_producer::HitProducer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::log_communication::LogCommunication;
use crate::i::manifest::Manifest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_readback::MockReadback;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_updates::MockUpdates;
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
