use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::result::Result::Err;

#[test]
fn copy_with_stale_region_is_rejected() {
    let b = backendCpu();
    let src = b.allocate(ArenaKind::Weights, G, 1).unwrap();
    let dst = b.allocate(ArenaKind::Weights, G, 1).unwrap();
    b.free(&dst).unwrap();
    assert_eq!(b.copy(& src, & dst), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.copy(& dst, & src), Err(BackendErrorMemory::StaleRegion));
}
