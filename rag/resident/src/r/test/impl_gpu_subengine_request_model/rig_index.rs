use crate::h::index_shared::IndexShared;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
use std::sync::Arc;

pub(crate) struct RigIndex {
    pub(crate) backend: Arc<MockBackendFixture>,
    pub(crate) shared: Arc<IndexShared>,
    pub(crate) _vram: Arc<VramManager>,
}
