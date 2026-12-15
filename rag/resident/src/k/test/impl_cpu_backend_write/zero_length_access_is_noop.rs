use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn zero_length_access_is_noop() {
    let b = backendCpu();
    let r = b.allocate(Weights, G, 1).unwrap();
    assert_eq!(b.write(& r, G, & []), Ok(()));
    assert_eq!(b.read(& r, 0, & mut []), Ok(()));
    b.free(&r).unwrap();
    assert_eq!(b.write(& r, 0, & []), Err(BackendErrorMemory::StaleRegion));
}
