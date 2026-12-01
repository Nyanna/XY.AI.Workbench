use crate::q::gpu_device_manager::GpuDeviceManager;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn device_manager_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<GpuDeviceManager>();
}
