use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn dimension_overflow_is_reported() {
    let c = CpuBatchCompute::new();
    let a = FloatBatch::new(usize::MAX, 0, Vec::new()).unwrap();
    let b = FloatBatch::new(0, 2, Vec::new()).unwrap();
    assert_eq!(c.run(BatchKernel::MatMul, & [& a, & b]), Err(ComputeError::Overflow));
}
