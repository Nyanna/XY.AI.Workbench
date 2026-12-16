use crate::i::gpu_measurer::GpuMeasurer;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_rig::MockRig;
use std::sync::Arc;

pub(crate) struct FxGpu {
    pub(crate) gpu: GpuMeasurer<8>,
    pub(crate) rigGpu: Arc<MockRig>,
    pub(crate) launcher: Arc<MockLauncherGpuMeasurer>,
}
