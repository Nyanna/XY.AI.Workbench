use crate::f::gpu_error::GpuError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn gpu_error_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<GpuError>();
}
