use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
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
fn access_region_addresses_its_own_bytes() {
    let b = backendCpu();
    let first = b.allocate(ArenaKind::Weights, G, 1).unwrap();
    let second = b.allocate(ArenaKind::Weights, G, 1).unwrap();
    b.access(&second).unwrap().write(0, &[3; G as usize]).unwrap();
    let mut out = [0u8; G as usize];
    b.read(&first, 0, &mut out).unwrap();
    assert!(out.iter().all(|& x | x == 0));
    assert_eq!(
        b.access(& first).unwrap().write(G as usize - 4, & [1; 8]),
        Err(AccessError::OutOfBounds { offset : G as usize - 4, len : 8, region_len : G
        as usize })
    );
}
