use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn access_to_freed_region_is_stale() {
    let b = backendCpu();
    let r = b.allocate(Weights, G, 1).unwrap();
    b.free(&r).unwrap();
    let mut out = [0u8; 4];
    assert_eq!(b.read(& r, 0, & mut out), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.write(& r, 0, & out), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.free(& r), Err(BackendErrorMemory::StaleRegion));
}
