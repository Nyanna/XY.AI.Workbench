use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::a::lock::lock;

impl FxGpu {
    pub(crate) fn warmed(&self) -> bool {
        lock(&self.gpu.state).warmed
    }
}
