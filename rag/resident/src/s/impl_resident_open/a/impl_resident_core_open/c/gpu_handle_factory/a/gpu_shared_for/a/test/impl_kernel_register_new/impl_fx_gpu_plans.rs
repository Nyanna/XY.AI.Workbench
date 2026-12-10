#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fx_gpu::FxGpu;
use crate::i::gpu_measurer::GpuMeasurer;
use crate::f::gpu_state_gpu::GpuStateGpu;
use crate::a::plan::Plan;
use crate::a::lock::lock;
use std::iter::Iterator;
use std::vec::Vec;

impl FxGpu {
    pub(crate) fn plans(&self) -> Vec<Plan> {
        lock(&self.gpu.state).plans.values().copied().collect()
    }
}
