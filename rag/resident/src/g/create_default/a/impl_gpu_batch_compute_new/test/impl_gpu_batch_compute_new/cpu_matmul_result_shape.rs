use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::pattern::pattern;
use crate::a::batch_kernel::BatchKernel::MatMul;

#[test]
fn cpu_matmul_result_shape() {
    let c = CpuBatchCompute::new();
    let out = c
        .run(MatMul, &[&pattern(3, 4, 0.1), &pattern(4, 5, 0.2)])
        .unwrap();
    assert_eq!((out.rows(), out.cols()), (3, 5));
}
