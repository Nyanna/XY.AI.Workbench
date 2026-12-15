use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::result::Result::Ok;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn available_tracks_one_arena() {
    let b = backendCpu();
    assert_eq!(b.available(ArenaKind::Weights), Ok(64 * KIB));
    assert_eq!(b.available(ArenaKind::Staging), Ok(0));
    let r = b.allocate(Weights, 1000, 1).unwrap();
    assert_eq!(b.available(ArenaKind::Weights), Ok(64 * KIB - r.len()));
    assert_eq!(b.available(ArenaKind::IndexSegments), Ok(64 * KIB));
    b.free(&r).unwrap();
    assert_eq!(b.available(ArenaKind::Weights), Ok(64 * KIB));
}
