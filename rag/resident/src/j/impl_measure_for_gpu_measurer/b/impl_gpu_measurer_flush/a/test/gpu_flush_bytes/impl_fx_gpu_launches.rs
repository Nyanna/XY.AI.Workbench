#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
use std::sync::atomic::Ordering;

impl FxGpu {
    pub(crate) fn launches(&self) -> usize {
        self.launcher.launches.load(Ordering::SeqCst)
    }
}
