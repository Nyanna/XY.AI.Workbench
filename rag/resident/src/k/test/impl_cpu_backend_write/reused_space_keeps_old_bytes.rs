use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::iter::Iterator;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn reused_space_keeps_old_bytes() {
    let b = backendCpu();
    let r = b.allocate(Weights, G, 1).unwrap();
    b.write(&r, 0, &[9; G as usize]).unwrap();
    b.free(&r).unwrap();
    let r2 = b.allocate(Weights, G, 1).unwrap();
    assert_eq!(r2.offset(), r.offset());
    let mut out = [0u8; G as usize];
    b.read(&r2, 0, &mut out).unwrap();
    assert!(out.iter().all(|& x | x == 9));
}
