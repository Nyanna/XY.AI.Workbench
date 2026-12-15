use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;
use std::iter::Iterator;
use crate::a::batch_kernel::BatchKernel::SoftmaxLastDim;

#[test]
fn cpu_softmax_rows_sum_to_one() {
    let c = CpuBatchCompute::new();
    let x = fb(2, 3, &[1.0, 2.0, 3.0, 1000.0, 1000.0, 1000.0]);
    let out = c.run(SoftmaxLastDim, &[&x]).unwrap();
    for row in out.as_slice().chunks(3) {
        assert!((row.iter().sum::< f32 > () - 1.0).abs() < 1e-5);
    }
    let s = out.as_slice();
    assert!(s[0] < s[1] && s[1] < s[2]);
    assert!((s[3] - 1.0 / 3.0).abs() < 1e-6);
}
