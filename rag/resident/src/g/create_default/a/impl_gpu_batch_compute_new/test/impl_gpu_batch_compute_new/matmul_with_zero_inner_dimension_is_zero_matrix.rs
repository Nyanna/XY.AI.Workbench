use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;
use crate::a::batch_kernel::BatchKernel::MatMul;

#[test]
fn matmul_with_zero_inner_dimension_is_zero_matrix() {
    let c = CpuBatchCompute::new();
    let r = c.run(MatMul, &[&fb(2, 0, &[]), &fb(0, 3, &[])]).unwrap();
    assert_eq!(r, fb(2, 3, & [0.0; 6]));
}
