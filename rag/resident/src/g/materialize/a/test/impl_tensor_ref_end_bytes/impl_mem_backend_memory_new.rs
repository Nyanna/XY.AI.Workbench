#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

impl MemBackendMemory {
    pub(crate) fn new(len: usize) -> Arc<MemBackendMemory> {
        Arc::new(MemBackendMemory {
            bytes: Mutex::new(vec![0; len]),
            calls: AtomicUsize::new(0),
            fail: None,
        })
    }
}
