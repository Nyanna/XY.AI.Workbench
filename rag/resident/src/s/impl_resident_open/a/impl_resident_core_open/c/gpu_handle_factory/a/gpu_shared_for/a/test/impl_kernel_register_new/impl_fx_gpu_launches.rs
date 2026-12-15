use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl FxGpu {
    pub(crate) fn launches(&self) -> usize {
        self.launcher.launches.load(SeqCst)
    }
}
