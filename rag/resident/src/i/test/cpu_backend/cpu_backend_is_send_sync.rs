use crate::i::cpu_backend::CpuBackend;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn cpu_backend_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<CpuBackend>();
}
