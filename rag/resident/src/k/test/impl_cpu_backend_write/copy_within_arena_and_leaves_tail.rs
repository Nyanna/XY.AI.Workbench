use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn copy_within_arena_and_leaves_tail() {
    let b = backendCpu();
    let src = b.allocate(ArenaKind::Weights, G, 1).unwrap();
    let dst = b.allocate(ArenaKind::Weights, 2 * G, 1).unwrap();
    let pattern: Vec<u8> = (0..G as usize).map(|i| i as u8).collect();
    b.write(&src, 0, &pattern).unwrap();
    b.write(&dst, 0, &[0xEE; 2 * G as usize]).unwrap();
    b.copy(&src, &dst).unwrap();
    let mut out = [0u8; 2 * G as usize];
    b.read(&dst, 0, &mut out).unwrap();
    assert_eq!(& out[..G as usize], & pattern[..]);
    assert!(out[G as usize..].iter().all(|& x | x == 0xEE));
}
