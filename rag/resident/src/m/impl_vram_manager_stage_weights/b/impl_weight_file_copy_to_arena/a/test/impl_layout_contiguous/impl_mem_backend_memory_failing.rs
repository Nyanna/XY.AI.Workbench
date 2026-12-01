#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

impl MemBackendMemory {
    pub(crate) fn failing(len: usize, text: &str) -> Arc<MemBackendMemory> {
        Arc::new(MemBackendMemory {
            bytes: Mutex::new(vec![0; len]),
            calls: AtomicUsize::new(0),
            fail: Some(text.to_string()),
        })
    }
}
