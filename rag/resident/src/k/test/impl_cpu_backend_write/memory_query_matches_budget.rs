use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget::Budget;
use crate::i::cpu_backend::CpuBackend;
use crate::a::mem_info::MemInfo;
use crate::e::memory_backend::MemoryBackend;
use crate::b::memory_query::MemoryQuery;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use crate::a::arena_kind::ArenaKind::Workspace;

#[test]
fn memory_query_matches_budget() {
    let b = backendCpu();
    let _r = b.allocate(Workspace, 500, 1).unwrap();
    let info = b.query().unwrap();
    let budget = b.budget().unwrap();
    assert_eq!(info.free, budget.free);
    assert_eq!(info.total, budget.total);
}
