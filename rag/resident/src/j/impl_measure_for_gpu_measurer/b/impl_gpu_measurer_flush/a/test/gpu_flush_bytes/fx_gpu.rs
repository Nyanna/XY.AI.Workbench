use crate::i::gpu_measurer::GpuMeasurer;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_launcher_gpu_measurer::MockLauncherGpuMeasurer;
#[cfg(test)]
use crate::j::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::tests::mock_rig::MockRig;
use std::sync::Arc;

pub(crate) struct FxGpu {
    pub(crate) gpu: GpuMeasurer<8>,
    pub(crate) rigGpu: Arc<MockRig>,
    pub(crate) launcher: Arc<MockLauncherGpuMeasurer>,
}
