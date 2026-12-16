use crate::a::d_type_d::DTypeD;
use crate::b::doorbell::Doorbell;
use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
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
