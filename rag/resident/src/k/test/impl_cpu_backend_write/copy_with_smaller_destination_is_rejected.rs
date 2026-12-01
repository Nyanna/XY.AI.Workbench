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
use std::result::Result::Err;

#[test]
fn copy_with_smaller_destination_is_rejected() {
    let b = backendCpu();
    let src = b.allocate(ArenaKind::Weights, 2 * G, 1).unwrap();
    let dst = b.allocate(ArenaKind::Weights, G, 1).unwrap();
    b.write(&src, 0, &[5; 2 * G as usize]).unwrap();
    assert_eq!(b.copy(& src, & dst), Err(BackendErrorMemory::StaleRegion));
    let mut out = [1u8; G as usize];
    b.read(&dst, 0, &mut out).unwrap();
    assert!(out.iter().all(|& x | x == 0));
}
