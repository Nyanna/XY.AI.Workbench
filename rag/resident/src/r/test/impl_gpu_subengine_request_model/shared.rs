use crate::i::gpu_shared::GpuShared;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::shared_with::shared_with;

pub(crate) fn shared() -> GpuShared {
    shared_with(ModelRegistry::with_builtin())
}
