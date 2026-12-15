use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl MemBackendMemory {
    pub(crate) fn calls(&self) -> usize {
        self.calls.load(SeqCst)
    }
}
