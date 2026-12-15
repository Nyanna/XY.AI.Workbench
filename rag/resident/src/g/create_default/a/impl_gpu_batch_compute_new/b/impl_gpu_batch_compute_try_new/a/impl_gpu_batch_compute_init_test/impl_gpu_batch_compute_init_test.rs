use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use crate::g::create_default::a::impl_gpu_batch_compute_new::a::unavailable_batch::unavailableBatch;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::batch_kernel::BatchKernel::Add;

impl GpuBatchCompute {
    pub(crate) fn init_test(&self) -> Result<(), ComputeError> {
            let a = FloatBatch::new(1, 1, vec![1.5])?;
            let b = FloatBatch::new(1, 1, vec![2.25])?;
            let out = self
                .exec(Add, &[&a, &b], (1, 1))
                .map_err(unavailableBatch)?;
            if out.as_slice() != [3.75f32] {
                return Err(unavailableBatch("init test returned a wrong value"));
            }
            Ok(())
        }
}
