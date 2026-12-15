use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use crate::a::arena_kind::ArenaKind::IndexSegments;

#[test]
fn write_read_roundtrip_with_offset() {
    let b = backendCpu();
    let r = b.allocate(IndexSegments, 256, 1).unwrap();
    b.write(&r, 10, &[1, 2, 3, 4]).unwrap();
    let mut out = [0u8; 6];
    b.read(&r, 9, &mut out).unwrap();
    assert_eq!(out, [0, 1, 2, 3, 4, 0]);
}
