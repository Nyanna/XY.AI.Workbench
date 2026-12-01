use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget::Budget;
use crate::i::cpu_backend::CpuBackend;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::caps_cpu::capsCpu;

#[test]
fn budget_tracks_allocations() {
    let b = backendCpu();
    let total = 64 * KIB + 64 * KIB + 16 * KIB + 4 * KIB + 16 * KIB;
    let before = b.budget().unwrap();
    assert_eq!(before.total, total);
    assert_eq!(before.free, total);
    assert_eq!(before.generation_reserve, capsCpu().generation_reserve(4));
    let r = b.allocate(ArenaKind::Weights, 1000, 1).unwrap();
    let after = b.budget().unwrap();
    assert_eq!(after.free, total - r.len());
    assert!(after.free <= after.total);
    b.free(&r).unwrap();
    assert_eq!(b.budget().unwrap().free, total);
}
