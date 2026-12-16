use crate::h::gpu_kernels::GpuKernels;

impl<const DIM: usize> GpuKernels<DIM> {
    pub(crate) const DIM_U32: u32 = {
        const MAX_DIM: usize = u32::MAX as usize;
        match DIM {
            1..=MAX_DIM => DIM as u32,
            _ => panic!("GPU kernel dimension is outside the nonzero u32 range"),
        }
    };
}
