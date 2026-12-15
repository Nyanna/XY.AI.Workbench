use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::pattern::pattern;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::batch_kernel::BatchKernel::MatMul;
use std::thread::spawn;

#[test]
fn concurrent_runs_on_one_instance() {
    let c: Arc<dyn BatchCompute> = Arc::new(CpuBatchCompute::new());
    let a = Arc::new(pattern(8, 8, 0.3));
    let expected = c.run(MatMul, &[&a, &a]).unwrap();
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let (c, a) = (c.clone(), a.clone());
            spawn(move || c.run(MatMul, &[&a, &a]).unwrap())
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap(), expected);
    }
}
