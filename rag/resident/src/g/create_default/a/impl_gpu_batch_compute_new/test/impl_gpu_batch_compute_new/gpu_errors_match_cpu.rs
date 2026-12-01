use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::gpu_or_skip::gpu_or_skip;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::pattern::pattern;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
    fn gpu_errors_match_cpu() {
        let Some(gpu) = gpu_or_skip() else { return };
        let a = pattern(2, 3, 0.0);
        assert!(
            matches!(gpu.run(BatchKernel::MatMul, & [& a, & a]),
            Err(ComputeError::Mismatch(_)))
        );
        assert!(
            matches!(gpu.run(BatchKernel::Add, & [& a]), Err(ComputeError::Mismatch(_)))
        );
    }
