use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::e::memory_backend::MemoryBackend;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::b::region_handle::RegionHandle;
use crate::a::transfer_direction::TransferDirection;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::pinned::pinned;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;

#[test]
fn transfer_error_ordering() {
    let Some(b) = backendGpu() else { return };
    let a = b.allocate(Weights, 256, 1).unwrap();
    let a2 = b.allocate(Weights, 256, 1).unwrap();
    let w = b.allocate(Workspace, 256, 1).unwrap();
    let same = b.copy_d2d(&a, &a2, 16).unwrap_err();
    assert_eq!(
        same, BackendErrorMemory::Transfer { direction : TransferDirection::D2D, reason :
        "same arena".to_string() }
    );
    assert!(
        matches!(b.copy_d2d(& a, & w, 257), Err(BackendErrorMemory::Transfer { direction :
        TransferDirection::D2D, .. }))
    );
    assert!(
        matches!(b.upload(& a, HostSource::Pageable(& [0u8; 300])),
        Err(BackendErrorMemory::Transfer { direction : TransferDirection::H2D, .. }))
    );
    let big = pinned(&b, &vec![0; 300]);
    assert!(
        matches!(b.download(& a, & big), Err(BackendErrorMemory::Transfer { direction :
        TransferDirection::D2H, .. }))
    );
    b.free(&w).unwrap();
    assert_eq!(b.copy_d2d(& a, & w, 16).unwrap_err(), BackendErrorMemory::StaleRegion);
    assert_eq!(
        b.upload(& w, HostSource::Pageable(& [0u8; 4])).unwrap_err(),
        BackendErrorMemory::StaleRegion
    );
}
