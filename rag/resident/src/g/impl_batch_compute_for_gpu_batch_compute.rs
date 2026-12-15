use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::device_kind::DeviceKind;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use crate::b::backend_batch::backendBatch;
use crate::c::check_operands::check_operands::check_operands;
use crate::c::trivial_result::trivial_result;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::device_kind::DeviceKind::GpuKind;

impl BatchCompute for GpuBatchCompute {
    fn kind(&self) -> DeviceKind {
        GpuKind
        }

    fn run(
            &self,
            kernel: BatchKernel,
            inputs: &[&FloatBatch],
        ) -> Result<FloatBatch, ComputeError> {
            let shape = check_operands(kernel, inputs)?;
            if let Some(done) = trivial_result(kernel, inputs, shape)? {
                return Ok(done);
            }
            match catch_unwind(AssertUnwindSafe(|| self.exec(kernel, inputs, shape))) {
                Ok(r) => r,
                Err(_) => Err(backendBatch("panic inside the gpu library")),
            }
        }
}
