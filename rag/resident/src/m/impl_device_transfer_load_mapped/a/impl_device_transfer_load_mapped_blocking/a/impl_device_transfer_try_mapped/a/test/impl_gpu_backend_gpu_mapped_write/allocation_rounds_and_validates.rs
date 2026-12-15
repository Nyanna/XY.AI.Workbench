use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::test_mib_gpu::TEST_MIBGpu;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use std::option::Option::Some;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn allocation_rounds_and_validates() {
    let Some(b) = backendGpu() else { return };
    let r = b.allocate(Weights, 100, 16).unwrap();
    assert_eq!(r.len(), 256);
    assert_eq!(r.offset() % 256, 0);
    for (size, align) in [(0, 1), (8, 0), (8, 3), (8, 512), (u64::MAX, 1)] {
        assert_eq!(
            b.allocate(ArenaKind::Weights, size, align),
            Err(BackendErrorMemory::AllocationFailed)
        );
    }
    assert!(
        matches!(b.allocate(ArenaKind::Weights, 16 * TEST_MIBGpu, 1),
        Err(BackendErrorMemory::OutOfMemory { .. }))
    );
    assert!(
        matches!(b.allocate(ArenaKind::Staging, 256, 1), Err(BackendErrorMemory::OutOfMemory {
        .. }))
    );
    b.free(&r).unwrap();
    assert_eq!(b.free(& r), Err(BackendErrorMemory::StaleRegion));
}
