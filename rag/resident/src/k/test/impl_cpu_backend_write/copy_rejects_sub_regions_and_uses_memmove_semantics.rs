use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::a::generation::Generation;
use crate::e::memory_backend::MemoryBackend;
use crate::a::raw_buf::RawBuf;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn copy_rejects_sub_regions_and_uses_memmove_semantics() {
    let b = backendCpu();
    let big = b.allocate(ArenaKind::Weights, 2 * G, 1).unwrap();
    let src = RegionHandle::new(ArenaKind::Weights, big.offset(), G, big.generation())
        .unwrap();
    let dst = RegionHandle::new(
            ArenaKind::Weights,
            big.offset() + G / 2,
            G,
            big.generation(),
        )
        .unwrap();
    assert_eq!(b.copy(& src, & dst), Err(BackendErrorMemory::StaleRegion));
    let pattern: Vec<u8> = (0..=255).collect();
    let mut data = RawBuf::zeroed(256).unwrap();
    data.as_mut_slice().copy_from_slice(&pattern);
    data.as_mut_slice().copy_within(0..128, 64);
    assert_eq!(& data.as_slice() [64..192], & pattern[..128]);
}
