use crate::m::gpu_manager::GpuManager;
use crate::l::inner_state::InnerState;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn gpu_manager_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<GpuManager>();
    check::<InnerState>();
}
