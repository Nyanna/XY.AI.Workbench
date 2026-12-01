use crate::d::cpu_kernel_register::CpuKernelRegister;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn cpu_kernel_register_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<CpuKernelRegister>();
}
