use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::c::rounded_len::a::max_align_memory::MAX_ALIGNMemory;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;

#[test]
fn allocation_is_rounded_and_aligned() {
    let b = backendCpu();
    let r1 = b.allocate(ArenaKind::Weights, 1, 64).unwrap();
    let r2 = b.allocate(ArenaKind::Weights, G + 1, 32).unwrap();
    let r3 = b.allocate(ArenaKind::Weights, 1, MAX_ALIGNMemory).unwrap();
    assert_eq!(r1.len(), G);
    assert_eq!(r2.len(), 2 * G);
    assert_eq!(r3.len(), G);
    for r in [r1, r2, r3] {
        assert_eq!(r.offset() % G, 0);
    }
    assert_ne!(r1.offset(), r2.offset());
}
