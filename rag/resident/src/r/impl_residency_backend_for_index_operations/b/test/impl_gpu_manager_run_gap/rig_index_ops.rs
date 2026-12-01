#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::f::index_manager::IndexManager;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

pub(crate) struct RigIndexOps {
    pub(crate) manager: Arc<IndexManager>,
    pub(crate) index: Arc<ReferenceIndex>,
    pub(crate) services: Arc<FakeServices>,
    pub(crate) gpu: Arc<GpuManager>,
    pub(crate) queue: LoadedQueue,
    pub(crate) ops: IndexOperations,
}
