use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use std::sync::atomic::Ordering::SeqCst;

impl FxGpu {
    pub(crate) fn launches(&self) -> usize {
        self.launcher.launches.load(SeqCst)
    }
}
