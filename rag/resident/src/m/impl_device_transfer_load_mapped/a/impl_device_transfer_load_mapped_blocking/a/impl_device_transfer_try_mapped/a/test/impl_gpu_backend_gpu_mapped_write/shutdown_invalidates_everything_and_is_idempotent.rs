use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn shutdown_invalidates_everything_and_is_idempotent() {
    let Some(b) = backendGpu() else { return };
    let r = b.allocate(Weights, 256, 1).unwrap();
    let m = b.allocate(MappedHost, 256, 1).unwrap();
    b.shutdown();
    b.shutdown();
    assert_eq!(b.mapped_device_addr(), None);
    assert_eq!(
        b.upload(& r, HostSource::Pageable(& [1])).unwrap_err(),
        BackendErrorMemory::StaleRegion
    );
    assert_eq!(b.mapped_write(& m, 0, & [1]), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.available(ArenaKind::Weights), Ok(0));
}
