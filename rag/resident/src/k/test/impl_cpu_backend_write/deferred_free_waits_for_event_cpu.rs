use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget::Budget;
use crate::i::cpu_backend::CpuBackend;
use crate::d::event::Event;
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use crate::e::memory_backend::MemoryBackend;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::arena_kind::ArenaKind::ParameterBlock;

#[test]
fn deferred_free_waits_for_eventCpu() {
    let b = backendCpu();
    let r = b.allocate(ParameterBlock, 4 * KIB, 1).unwrap();
    let (ev, ctl) = Event::mock();
    b.free_deferred(&r, ev.clone()).unwrap();
    let budget = b.budget().unwrap();
    assert_eq!(budget.free, budget.total - 4 * KIB);
    assert_eq!(b.available(ArenaKind::ParameterBlock), Ok(0));
    let mut out = [0u8; 4];
    assert!(b.read(& r, 0, & mut out).is_ok());
    assert_eq!(b.free(& r), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.free_deferred(& r, ev), Err(BackendErrorMemory::StaleRegion));
    assert_eq!(b.reap(), 0);
    assert!(
        matches!(b.allocate(ArenaKind::ParameterBlock, 64, 1),
        Err(BackendErrorMemory::OutOfMemory { .. }))
    );
    ctl.complete();
    assert_eq!(b.reap(), 1);
    assert_eq!(b.read(& r, 0, & mut out), Err(BackendErrorMemory::StaleRegion));
    assert!(b.allocate(ArenaKind::ParameterBlock, 64, 1).is_ok());
}
