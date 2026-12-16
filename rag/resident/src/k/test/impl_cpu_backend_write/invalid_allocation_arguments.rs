use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::c::rounded_len::a::max_align_memory::MAX_ALIGNMemory;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use crate::a::arena_kind::ArenaKind::Weights;
use std::result::Result::Err;

#[test]
fn invalid_allocation_arguments() {
    let b = backendCpu();
    let w = Weights;
    assert_eq!(b.allocate(w, 0, 1), Err(BackendErrorMemory::AllocationFailed));
    assert_eq!(b.allocate(w, 8, 0), Err(BackendErrorMemory::AllocationFailed));
    assert_eq!(b.allocate(w, 8, 3), Err(BackendErrorMemory::AllocationFailed));
    assert_eq!(b.allocate(w, 8, MAX_ALIGNMemory * 2), Err(BackendErrorMemory::AllocationFailed));
    assert_eq!(b.allocate(w, u64::MAX, 1), Err(BackendErrorMemory::AllocationFailed));
    assert_eq!(
        b.allocate(ArenaKind::Staging, 8, 1), Err(BackendErrorMemory::AllocationFailed)
    );
}
