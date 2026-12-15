use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::close_batch::closeBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;
use crate::a::batch_kernel::BatchKernel::SoftmaxLastDim;
use std::f32::consts::E;

#[test]
fn cpu_softmax_matches_formula() {
    let c = CpuBatchCompute::new();
    let out = c.run(SoftmaxLastDim, &[&fb(1, 2, &[0.0, 1.0])]).unwrap();
    let e = E;
    assert!(closeBatch(out.as_slice(), & [1.0 / (1.0 + e), e / (1.0 + e)]));
}
