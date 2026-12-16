use crate::a::device_handle::DeviceHandle;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::d::subengine_config::SubengineConfig;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine_fn::rigSubengine;

pub(crate) fn gpu_rig() -> RigSubengine {
    rigSubengine(configSubengine("gpu0", DeviceHandle::Gpu(0)))
}
