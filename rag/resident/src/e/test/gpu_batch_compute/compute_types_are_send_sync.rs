use crate::a::batch_kernel::BatchKernel;
use crate::a::compute_error::ComputeError;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::device_kind::DeviceKind;
use crate::a::float_batch::FloatBatch;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn compute_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<FloatBatch>();
    check::<BatchKernel>();
    check::<DeviceKind>();
    check::<ComputeError>();
    check::<CpuBatchCompute>();
    check::<GpuBatchCompute>();
}
