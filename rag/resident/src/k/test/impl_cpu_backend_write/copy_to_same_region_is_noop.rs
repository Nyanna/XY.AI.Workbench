use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn copy_to_same_region_is_noop() {
    let b = backendCpu();
    let r = b.allocate(Weights, G, 1).unwrap();
    let pattern: Vec<u8> = (0..G as usize).map(|i| i as u8).collect();
    b.write(&r, 0, &pattern).unwrap();
    b.copy(&r, &r).unwrap();
    let mut out = [0u8; G as usize];
    b.read(&r, 0, &mut out).unwrap();
    assert_eq!(& out[..], & pattern[..]);
}
