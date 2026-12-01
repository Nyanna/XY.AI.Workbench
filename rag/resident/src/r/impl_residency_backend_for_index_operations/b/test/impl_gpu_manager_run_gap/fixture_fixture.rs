#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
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
