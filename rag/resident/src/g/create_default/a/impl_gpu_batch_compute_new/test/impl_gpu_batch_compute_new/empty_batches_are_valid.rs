use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::pattern::pattern;
use crate::a::batch_kernel::BatchKernel::Add;
use crate::a::batch_kernel::BatchKernel::MatMul;
use crate::a::batch_kernel::BatchKernel::Mul;
use crate::a::batch_kernel::BatchKernel::SoftmaxLastDim;

#[test]
fn empty_batches_are_valid() {
    let c = CpuBatchCompute::new();
    let e03 = fb(0, 3, &[]);
    let e30 = fb(3, 0, &[]);
    let r = c.run(Add, &[&e03, &e03]).unwrap();
    assert_eq!((r.rows(), r.cols(), r.as_slice().len()), (0, 3, 0));
    let r = c.run(Mul, &[&e30, &e30]).unwrap();
    assert_eq!((r.rows(), r.cols(), r.as_slice().len()), (3, 0, 0));
    let r = c.run(SoftmaxLastDim, &[&e30]).unwrap();
    assert_eq!((r.rows(), r.cols(), r.as_slice().len()), (3, 0, 0));
    let r = c.run(SoftmaxLastDim, &[&e03]).unwrap();
    assert_eq!((r.rows(), r.cols(), r.as_slice().len()), (0, 3, 0));
    let r = c.run(MatMul, &[&e03, &pattern(3, 2, 0.0)]).unwrap();
    assert_eq!((r.rows(), r.cols(), r.as_slice().len()), (0, 2, 0));
}
