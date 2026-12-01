use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::d::subengine_config::SubengineConfig;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine_fn::rigSubengine;

pub(crate) fn gpu_rig() -> RigSubengine {
    rigSubengine(configSubengine("gpu0", DeviceHandle::Gpu(0)))
}
