use crate::p::gpu_subengine::GpuSubengine;
use crate::o::index_memory::IndexMemory;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn subengine_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<IndexMemory>();
    check::<GpuSubengine>();
}
