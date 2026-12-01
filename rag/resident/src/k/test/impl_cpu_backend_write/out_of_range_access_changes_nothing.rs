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
fn out_of_range_access_changes_nothing() {
    let b = backendCpu();
    let r = b.allocate(ArenaKind::Weights, G, 1).unwrap();
    let next = b.allocate(ArenaKind::Weights, G, 1).unwrap();
    b.write(&next, 0, &[7; G as usize]).unwrap();
    assert_eq!(b.write(& r, G - 4, & [1; 8]), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.write(& r, u64::MAX, & [1; 8]), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.write(& r, G + 1, & []), Err(BackendErrorMemory::StaleRegion));
    let mut out = [0u8; G as usize];
    b.read(&r, 0, &mut out).unwrap();
    assert!(out.iter().all(|& x | x == 0));
    b.read(&next, 0, &mut out).unwrap();
    assert!(out.iter().all(|& x | x == 7));
    let mut big = [0u8; G as usize + 1];
    assert_eq!(b.read(& r, 0, & mut big), Err(BackendErrorMemory::StaleRegion));
}
