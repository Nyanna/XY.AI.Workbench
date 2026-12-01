use crate::h::gpu_kernels::GpuKernels;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn gpu_kernels_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<GpuKernels<8>>();
}
