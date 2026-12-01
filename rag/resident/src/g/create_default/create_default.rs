use crate::b::batch_compute::BatchCompute;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use std::boxed::Box;
use std::result::Result::Err;
use std::result::Result::Ok;

/// Returns the GPU implementation when available, otherwise the CPU one. Never fails.
pub(crate) fn create_default() -> Box<dyn BatchCompute> {
    match GpuBatchCompute::new() {
        Ok(gpu) => Box::new(gpu),
        Err(_) => Box::new(CpuBatchCompute::new()),
    }
}

#[cfg(test)]
#[path = "test/create_default.rs"]
mod tests;
