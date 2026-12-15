use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;
use crate::a::batch_kernel::BatchKernel::Add;
use crate::a::batch_kernel::BatchKernel::Mul;

#[test]
fn cpu_add_and_mul() {
    let c = CpuBatchCompute::new();
    let a = fb(2, 2, &[1.0, 2.0, 3.0, 4.0]);
    let b = fb(2, 2, &[10.0, 20.0, 30.0, 40.0]);
    let sum = c.run(Add, &[&a, &b]).unwrap();
    assert_eq!(sum, fb(2, 2, & [11.0, 22.0, 33.0, 44.0]));
    let prod = c.run(Mul, &[&a, &b]).unwrap();
    assert_eq!(prod, fb(2, 2, & [10.0, 40.0, 90.0, 160.0]));
}
