use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::e::memory_backend::MemoryBackend;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::b::region_handle::RegionHandle;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::pinned::pinned;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::b::host_source::HostSource::Pageable;
use std::thread::spawn;

#[test]
fn concurrent_transfers_are_covered_by_their_events() {
    let Some(b) = backendGpu() else { return };
    let b = Arc::new(b);
    let handles: Vec<_> = (0..4u8)
        .map(|i| {
            let b = Arc::clone(&b);
            spawn(move || {
                let r = b.allocate(Weights, 256, 1).unwrap();
                let data = vec![i + 1; 256];
                b.upload(&r, Pageable(&data)).unwrap();
                let out = pinned(&b, &vec![0; 256]);
                b.download(&r, &out).unwrap().wait().unwrap();
                assert!(out.as_slice().iter().all(|& v | v == i + 1));
                b.free(&r).unwrap();
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}
