#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::a::lock::lock;

impl FxGpu {
    pub(crate) fn warmed(&self) -> bool {
        lock(&self.gpu.state).warmed
    }
}
