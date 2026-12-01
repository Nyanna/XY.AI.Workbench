use crate::a::compute_error::ComputeError;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use crate::g::create_default::a::impl_gpu_batch_compute_new::a::unavailable_batch::unavailableBatch;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl GpuBatchCompute {
    /// Fails with `GpuUnavailable` when no compatible GPU can be used.
        pub(crate) fn new() -> Result<Self, ComputeError> {
            match catch_unwind(AssertUnwindSafe(Self::try_new)) {
                Ok(r) => r,
                Err(_) => Err(unavailableBatch("panic during gpu initialisation")),
            }
        }
}

#[cfg(test)]
#[path = "test/impl_gpu_batch_compute_new.rs"]
mod tests;
