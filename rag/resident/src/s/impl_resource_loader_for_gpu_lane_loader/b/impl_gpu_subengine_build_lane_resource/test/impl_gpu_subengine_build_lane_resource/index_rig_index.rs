use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

pub(crate) struct IndexRigIndex {
    pub(crate) backend: Arc<MockBackendFixture>,
    pub(crate) sub: Arc<GpuSubengine>,
    pub(crate) id: IndexId,
    pub(crate) manager: Arc<IndexManager>,
    pub(crate) index: Arc<ReferenceIndex>,
}
