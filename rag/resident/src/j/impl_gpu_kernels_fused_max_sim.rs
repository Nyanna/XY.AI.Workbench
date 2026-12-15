use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::h::gpu_kernels::GpuKernels;
use crate::a::kernel_fused_maxsim::KERNEL_FUSED_MAXSIM;
use crate::a::kernel_params::KernelParams;
use crate::e::lane::Lane;
use std::result::Result;

impl<const DIM: usize> GpuKernels<DIM> {
    pub(crate) fn fused_max_sim(
        &self,
        lane: &mut Lane,
        doc_dtype: DTypeD,
        p: &KernelParams,
        acked: u64,
    ) -> Result<Event, GpuKernelError> {
        self.run(KERNEL_FUSED_MAXSIM, lane, doc_dtype, p, acked)
    }
}
