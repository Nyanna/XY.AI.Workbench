use crate::i::gpu_shared::GpuShared;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::shared_with::shared_with;

pub(crate) fn shared() -> GpuShared {
    shared_with(ModelRegistry::with_builtin())
}
