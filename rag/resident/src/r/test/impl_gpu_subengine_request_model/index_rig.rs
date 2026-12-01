use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::d::reference_index::ReferenceIndex;
use std::sync::Arc;

pub(crate) struct IndexRig {
    pub(crate) backend: Arc<MockBackendFixture>,
    pub(crate) sub: Arc<GpuSubengine>,
    pub(crate) id: IndexId,
    pub(crate) manager: Arc<IndexManager>,
    pub(crate) index: Arc<ReferenceIndex>,
}
