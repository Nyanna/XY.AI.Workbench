use crate::l::communication_slot::CommunicationSlot;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_communication::DirCommunication;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::flaky_index::FlakyIndex;
use crate::c::hit_producer::HitProducer;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::log_communication::LogCommunication;
use crate::i::manifest::Manifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_readback::MockReadback;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_updates::MockUpdates;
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
