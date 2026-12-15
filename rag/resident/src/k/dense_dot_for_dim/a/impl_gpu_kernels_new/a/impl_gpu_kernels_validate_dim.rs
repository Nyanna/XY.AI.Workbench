use crate::h::gpu_kernels::GpuKernels;
use std::convert::TryFrom;
use std::num::NonZeroU32;

impl<const DIM: usize> GpuKernels<DIM> {
    pub(crate) fn validate_dim() {
        u32::try_from(DIM)
            .ok()
            .and_then(NonZeroU32::new)
            .expect("GPU dimension must fit in a nonzero u32");
    }
}
