use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::device_kind::DeviceKind;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::close_batch::closeBatch;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::gpu_or_skip::gpu_or_skip;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::pattern::pattern;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
    fn gpu_matches_cpuBatch() {
        let Some(gpu) = gpu_or_skip() else { return };
        assert_eq!(gpu.kind(), DeviceKind::Gpu);
        let cpu = CpuBatchCompute::new();
        let a = pattern(5, 7, 0.1);
        let b = pattern(7, 4, 0.9);
        let s1 = pattern(5, 7, 1.7);
        let cases: Vec<(BatchKernel, Vec<&FloatBatch>)> = vec![
            (BatchKernel::MatMul, vec![& a, & b]), (BatchKernel::Add, vec![& a, & s1]),
            (BatchKernel::Mul, vec![& a, & s1]), (BatchKernel::SoftmaxLastDim, vec![&
            a]),
        ];
        for (k, ins) in cases {
            let g = gpu.run(k, &ins).unwrap();
            let c = cpu.run(k, &ins).unwrap();
            assert_eq!((g.rows(), g.cols()), (c.rows(), c.cols()), "{k:?}");
            assert!(closeBatch(g.as_slice(), c.as_slice()), "{k:?}");
        }
    }
