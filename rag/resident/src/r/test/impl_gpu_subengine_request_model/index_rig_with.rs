use crate::a::d_type::DType;
use crate::e::gpu_config::GpuConfig;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_rig::IndexRig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::d::reference_index::ReferenceIndex;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::subengine_with::subengine_with;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn index_rig_with(cfg: GpuConfig) -> IndexRig {
    let backend = MockBackendFixture::single();
    let sub = crate::r::impl_gpu_subengine_request_model::tests::subengine_with::subengine_with(&backend, cfg);
    let id = IndexId::new("docs");
    let manager = Arc::new(IndexManager::new(id.clone()));
    let index = ReferenceIndex::new_shared(DType::F32);
    assert!(manager.attach(Arc::clone(& index) as Arc < dyn Index >));
    IndexRig {
        backend,
        sub,
        id,
        manager,
        index,
    }
}
