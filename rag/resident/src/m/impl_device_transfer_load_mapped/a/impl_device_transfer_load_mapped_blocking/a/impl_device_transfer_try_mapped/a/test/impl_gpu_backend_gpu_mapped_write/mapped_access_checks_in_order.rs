use crate::a::access_error::AccessError;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use std::option::Option::Some;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn mapped_access_checks_in_order() {
    let Some(b) = backendGpu() else { return };
    let m = b.allocate(MappedHost, 512, 1).unwrap();
    b.mapped_write(&m, 10, &[1, 2, 3]).unwrap();
    let mut got = [0u8; 3];
    b.mapped_read(&m, 10, &mut got).unwrap();
    assert_eq!(got, [1, 2, 3]);
    b.mapped_write(&m, 0, &[]).unwrap();
    let w = b.allocate(Weights, 256, 1).unwrap();
    assert_eq!(
        b.mapped_read(& w, 0, & mut got), Err(BackendErrorMemory::ArenaMismatch { expected :
        ArenaKind::MappedHost, found : ArenaKind::Weights })
    );
    assert_eq!(
        b.mapped_write(& m, 510, & [0; 4]),
        Err(BackendErrorMemory::Access(AccessError::OutOfBounds { offset : 510, len : 4,
        region_len : 512 }))
    );
    assert!(
        matches!(b.mapped_write(& m, usize::MAX, & [0; 4]),
        Err(BackendErrorMemory::Access(AccessError::OutOfBounds { .. })))
    );
    b.free(&m).unwrap();
    assert_eq!(b.mapped_read(& m, 0, & mut got), Err(BackendErrorMemory::StaleRegion));
}
