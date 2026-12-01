use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::pattern::pattern;
use std::result::Result::Err;

#[test]
fn shape_mismatch_cases() {
    let c = CpuBatchCompute::new();
    let a = pattern(2, 3, 0.0);
    let b = pattern(3, 2, 0.0);
    assert!(
        matches!(c.run(BatchKernel::Add, & [& a, & b]), Err(ComputeError::Mismatch(_)))
    );
    assert!(
        matches!(c.run(BatchKernel::Mul, & [& a, & b]), Err(ComputeError::Mismatch(_)))
    );
    assert!(
        matches!(c.run(BatchKernel::MatMul, & [& a, & a]),
        Err(ComputeError::Mismatch(_)))
    );
}
