use crate::i::gpu_shared::GpuShared;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::shared_with::shared_with;

pub(crate) fn shared() -> GpuShared {
    shared_with(ModelRegistry::with_builtin())
}
