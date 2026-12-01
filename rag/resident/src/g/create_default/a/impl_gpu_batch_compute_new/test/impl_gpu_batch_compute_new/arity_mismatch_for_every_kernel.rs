#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::all_batch::ALLBatch;
use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;
use std::result::Result::Err;

#[test]
fn arity_mismatch_for_every_kernel() {
    let c = CpuBatchCompute::new();
    let a = fb(1, 1, &[1.0]);
    for k in ALLBatch {
        let too_many = vec![& a; k.arity() + 1];
        let none: [&FloatBatch; 0] = [];
        assert!(matches!(c.run(k, & too_many), Err(ComputeError::Mismatch(_))));
        assert!(matches!(c.run(k, & none), Err(ComputeError::Mismatch(_))));
    }
}
