use crate::b::batch_compute::BatchCompute;
use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::gpu_or_skip::gpu_or_skip;
use std::option::Option::Some;
use crate::a::batch_kernel::BatchKernel::MatMul;

#[test]
    fn gpu_empty_batches() {
        let Some(gpu) = gpu_or_skip() else { return };
        let r = gpu.run(MatMul, &[&fb(2, 0, &[]), &fb(0, 3, &[])]).unwrap();
        assert_eq!(r, fb(2, 3, & [0.0; 6]));
    }
