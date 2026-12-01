#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::fx_gpu::FxGpu;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_rig::MockRig;
use std::sync::atomic::Ordering;

impl FxGpu {
    pub(crate) fn flushes(&self) -> usize {
        self.rigGpu.flushes.load(Ordering::SeqCst)
    }
}
