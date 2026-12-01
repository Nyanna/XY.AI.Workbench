use crate::a::d_type::DType;
use crate::b::doorbell::Doorbell;
use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::rig_gpu::RigGpu;
use std::result::Result;

impl<const DIM: usize> RigGpu<DIM> {
    pub(crate) fn launch(
            &mut self,
            fused: bool,
            p: &KernelParams,
        ) -> Result<Event, GpuKernelError> {
            let acked = self.doorbell.acked();
            if fused {
                self.kernels.fused_max_sim(&mut self.lane, self.dtype, p, acked)
            } else {
                self.kernels.dense_dot(&mut self.lane, self.dtype, p, acked)
            }
        }
}
