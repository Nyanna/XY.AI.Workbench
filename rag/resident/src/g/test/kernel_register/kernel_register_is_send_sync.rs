use crate::g::kernel_register::KernelRegister;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn kernel_register_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<KernelRegister>();
}
