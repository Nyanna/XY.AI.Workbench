use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::clone::Clone;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn access_shares_bytes_with_backend() {
    let b = backendCpu();
    let r = b.allocate(Weights, 200, 1).unwrap();
    let acc = b.access(&r).unwrap();
    assert_eq!(acc.len(), r.len() as usize);
    acc.write(8, &[1, 2, 3]).unwrap();
    let mut out = [0u8; 3];
    b.read(&r, 8, &mut out).unwrap();
    assert_eq!(out, [1, 2, 3]);
    b.write(&r, 20, &[4, 5]).unwrap();
    let clone = acc.clone();
    let mut out2 = [0u8; 2];
    clone.read(20, &mut out2).unwrap();
    assert_eq!(out2, [4, 5]);
    assert!(clone.same_region(& acc));
}
