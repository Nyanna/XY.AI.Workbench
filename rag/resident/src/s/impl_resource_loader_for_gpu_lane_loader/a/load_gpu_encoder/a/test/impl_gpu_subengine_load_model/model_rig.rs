use crate::p::gpu_subengine::GpuSubengine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_dir_subengine::TestDirSubengine;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct ModelRig {
    pub(crate) _dir: TestDirSubengine,
    pub(crate) sub: Arc<GpuSubengine>,
    pub(crate) desc: Arc<ModelDescriptor>,
    pub(crate) calls: Arc<AtomicUsize>,
}
