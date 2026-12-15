use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::iter::Iterator;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn copy_between_arenas() {
    let b = backendCpu();
    let src = b.allocate(Weights, 100, 1).unwrap();
    let dst = b.allocate(MappedHost, 100, 1).unwrap();
    let pattern: Vec<u8> = (0..src.len() as usize).map(|i| i as u8).collect();
    b.write(&src, 0, &pattern).unwrap();
    b.copy(&src, &dst).unwrap();
    let mut out = vec![0u8; dst.len() as usize];
    b.read(&dst, 0, &mut out).unwrap();
    assert_eq!(out, pattern);
}
