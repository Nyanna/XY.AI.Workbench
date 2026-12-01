#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::all_batch::ALLBatch;
use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::pattern::pattern;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn inputs_are_unchanged() {
    let c = CpuBatchCompute::new();
    let a = pattern(3, 3, 0.5);
    let b = pattern(3, 3, 1.5);
    let (a0, b0) = (a.clone(), b.clone());
    for k in ALLBatch {
        let ins: Vec<&FloatBatch> = [&a, &b].into_iter().take(k.arity()).collect();
        c.run(k, &ins).unwrap();
    }
    assert_eq!((a, b), (a0, b0));
}
