use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;
use crate::a::batch_kernel::BatchKernel::MatMul;

#[test]
fn cpu_matmul_rectangular() {
    let c = CpuBatchCompute::new();
    let a = fb(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    let b = fb(3, 2, &[7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
    let out = c.run(MatMul, &[&a, &b]).unwrap();
    assert_eq!(out, fb(2, 2, & [58.0, 64.0, 139.0, 154.0]));
}
