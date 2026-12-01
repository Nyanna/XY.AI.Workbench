use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::e::memory_backend::MemoryBackend;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::backend_gpu::backendGpu;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::pinned::pinned;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn d2d_copies_and_zero_length_returns_event() {
    let Some(b) = backendGpu() else { return };
    let src = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    let dst = b.allocate(ArenaKind::IndexSegments, 256, 1).unwrap();
    let data: Vec<u8> = (0..256u32).map(|i| i as u8).collect();
    b.upload(&src, HostSource::Pageable(&data)).unwrap();
    b.copy_d2d(&src, &dst, 256).unwrap().wait().unwrap();
    let out = pinned(&b, &vec![0; 256]);
    b.download(&dst, &out).unwrap().wait().unwrap();
    assert_eq!(out.as_slice(), & data[..]);
    assert!(b.copy_d2d(& src, & dst, 0).unwrap().wait().is_ok());
}
