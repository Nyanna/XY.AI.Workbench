use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::result::Result::Err;
use std::string::ToString;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn access_reports_stale_after_free() {
    let b = backendCpu();
    let r = b.allocate(Weights, G, 1).unwrap();
    let acc = b.access(&r).unwrap();
    b.free(&r).unwrap();
    let mut out = [0u8; 4];
    assert_eq!(
        acc.read(0, & mut out), Err(AccessError::Backend("stale Region".to_string()))
    );
    assert_eq!(
        acc.write(0, & out), Err(AccessError::Backend("stale Region".to_string()))
    );
    assert_eq!(b.access(& r).unwrap_err(), BackendErrorMemory::StaleRegion);
}
