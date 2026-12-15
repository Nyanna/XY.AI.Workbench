use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::a::generation::Generation;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn foreign_region_is_stale() {
    let b = backendCpu();
    let other = backendCpu();
    let r = other.allocate(Weights, G, 1).unwrap();
    assert_eq!(b.free(& r), Err(BackendErrorMemory::StaleRegion));
    let staging = RegionHandle::new(Staging, 0, G, Generation(0)).unwrap();
    assert_eq!(b.free(& staging), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.access(& staging).unwrap_err(), BackendErrorMemory::StaleRegion);
}
