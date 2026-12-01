use crate::e::cuda_backend::CudaBackend;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn cuda_backend_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<CudaBackend>();
}
