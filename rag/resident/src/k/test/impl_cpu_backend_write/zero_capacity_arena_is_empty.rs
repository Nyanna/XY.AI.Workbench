use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::caps_cpu::capsCpu;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::arena_kind::ArenaKind::Workspace;

#[test]
fn zero_capacity_arena_is_empty() {
    let mut c = capsCpu();
    c.set(Workspace, 0);
    let b = CpuBackend::new(c, 1).unwrap();
    assert!(
        matches!(b.allocate(ArenaKind::Workspace, 1, 1), Err(BackendErrorMemory::OutOfMemory {
        free : 0, .. }))
    );
    assert_eq!(b.available(ArenaKind::Workspace), Ok(0));
}
