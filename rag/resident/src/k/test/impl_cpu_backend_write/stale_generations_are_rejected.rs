use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::a::generation::Generation;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::convert::From;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn stale_generations_are_rejected() {
    let b = backendCpu();
    let h = b.allocate(Weights, G, 1).unwrap();
    let big = h.with_generation(Generation(u64::from(u32::MAX) + 1));
    assert_eq!(b.free(& big), Err(BackendErrorMemory::StaleRegion));
    let wrong = h.with_generation(Generation(h.generation().0 + 1));
    assert_eq!(b.access(& wrong).unwrap_err(), BackendErrorMemory::StaleRegion);
    b.free(&h).unwrap();
    assert_eq!(b.access(& h).unwrap_err(), BackendErrorMemory::StaleRegion);
}
