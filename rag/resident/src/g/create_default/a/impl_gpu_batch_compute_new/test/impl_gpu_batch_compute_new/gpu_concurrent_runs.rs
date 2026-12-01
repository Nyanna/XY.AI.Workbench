use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::close_batch::closeBatch;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::gpu_or_skip::gpu_or_skip;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::pattern::pattern;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

#[test]
    fn gpu_concurrent_runs() {
        let Some(gpu) = gpu_or_skip() else { return };
        let gpu = Arc::new(gpu);
        let a = Arc::new(pattern(6, 6, 0.4));
        let expected = CpuBatchCompute::new()
            .run(BatchKernel::MatMul, &[&a, &a])
            .unwrap();
        let handles: Vec<_> = (0..4)
            .map(|_| {
                let (g, a) = (gpu.clone(), a.clone());
                std::thread::spawn(move || {
                    g.run(BatchKernel::MatMul, &[&a, &a]).unwrap()
                })
            })
            .collect();
        for h in handles {
            assert!(closeBatch(h.join().unwrap().as_slice(), expected.as_slice()));
        }
    }
