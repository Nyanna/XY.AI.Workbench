use crate::h::gpu_kernels::GpuKernels;

impl<const DIM: usize> GpuKernels<DIM> {
    pub(crate) const DIM_VALID: () = assert!(DIM >= 1 && DIM <= u32::MAX as usize);
}
