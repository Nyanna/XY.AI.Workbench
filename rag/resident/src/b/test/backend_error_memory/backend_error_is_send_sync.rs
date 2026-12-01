use crate::b::backend_error_memory::BackendErrorMemory;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn backend_error_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<BackendErrorMemory>();
}
