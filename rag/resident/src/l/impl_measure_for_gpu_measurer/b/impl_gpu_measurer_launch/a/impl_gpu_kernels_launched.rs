use crate::h::gpu_kernels::GpuKernels;
use crate::a::lock::lock;
use std::ops::Deref;

impl<const DIM: usize> GpuKernels<DIM> {
    /// Number of successfully launched batches (= number of the last batch).
    pub(crate) fn launched(&self) -> u64 {
        *lock(&self.launched)
    }
}
