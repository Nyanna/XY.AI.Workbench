use crate::i::gpu_measurer::GpuMeasurer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use std::sync::Arc;

pub(crate) struct FxGpu {
    pub(crate) gpu: GpuMeasurer<8>,
    pub(crate) rigGpu: Arc<MockRig>,
    pub(crate) launcher: Arc<MockLauncherGpuMeasurer>,
}
