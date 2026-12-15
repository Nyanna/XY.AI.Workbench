use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::iter::Iterator;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn new_arenas_are_zeroed() {
    let b = backendCpu();
    let r = b.allocate(Weights, 1000, 1).unwrap();
    let mut buf = vec![0xAAu8; r.len() as usize];
    b.read(&r, 0, &mut buf).unwrap();
    assert!(buf.iter().all(|& x | x == 0));
}
