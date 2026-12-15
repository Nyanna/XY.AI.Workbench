use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::ParameterBlock;

#[test]
fn exhaustion_reports_out_of_memory() {
    let b = backendCpu();
    let r = b.allocate(ParameterBlock, 4 * KIB, 1).unwrap();
    assert_eq!(
        b.allocate(ArenaKind::ParameterBlock, 100, 1), Err(BackendErrorMemory::OutOfMemory {
        arena : ArenaKind::ParameterBlock, requested : G, free : 0, })
    );
    b.free(&r).unwrap();
    assert!(b.allocate(ArenaKind::ParameterBlock, 100, 1).is_ok());
}
