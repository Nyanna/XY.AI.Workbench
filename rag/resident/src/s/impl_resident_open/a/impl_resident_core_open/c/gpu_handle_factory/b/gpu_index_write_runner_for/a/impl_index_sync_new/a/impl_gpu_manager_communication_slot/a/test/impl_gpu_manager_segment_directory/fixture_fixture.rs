#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::h::loaded_queue::LoadedQueue;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

pub(crate) struct FixtureFixture {
    pub(crate) services: Arc<FakeServices>,
    pub(crate) index: Arc<ReferenceIndex>,
    pub(crate) queue: LoadedQueue,
    pub(crate) manager: GpuManager,
}
