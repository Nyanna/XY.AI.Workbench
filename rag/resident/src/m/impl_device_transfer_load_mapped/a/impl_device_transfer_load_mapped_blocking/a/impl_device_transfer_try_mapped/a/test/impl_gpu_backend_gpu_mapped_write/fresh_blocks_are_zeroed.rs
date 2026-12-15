use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::memory_backend::MemoryBackend;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::b::region_handle::RegionHandle;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::pinned::pinned;
use std::iter::Iterator;
use std::option::Option::Some;
use crate::a::arena_kind::ArenaKind::Workspace;

#[test]
fn fresh_blocks_are_zeroed() {
    let Some(b) = backendGpu() else { return };
    let region = b.allocate(Workspace, 512, 1).unwrap();
    let out = pinned(&b, &vec![0xFF; 512]);
    b.download(&region, &out).unwrap().wait().unwrap();
    assert!(out.as_slice().iter().all(|& v | v == 0));
}
