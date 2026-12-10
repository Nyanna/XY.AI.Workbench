use crate::h::index_shared::IndexShared;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
use std::sync::Arc;

pub(crate) struct RigIndex {
    pub(crate) backend: Arc<MockBackendFixture>,
    pub(crate) shared: Arc<IndexShared>,
    pub(crate) _vram: Arc<VramManager>,
}
