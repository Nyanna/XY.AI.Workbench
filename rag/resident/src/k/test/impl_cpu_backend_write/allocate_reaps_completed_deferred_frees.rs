use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use crate::d::event::Event;
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use crate::e::memory_backend::MemoryBackend;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use crate::a::arena_kind::ArenaKind::ParameterBlock;

#[test]
fn allocate_reaps_completed_deferred_frees() {
    let b = backendCpu();
    let r = b.allocate(ParameterBlock, 4 * KIB, 1).unwrap();
    let (ev, ctl) = Event::mock();
    b.free_deferred(&r, ev).unwrap();
    ctl.complete();
    assert!(b.allocate(ArenaKind::ParameterBlock, 4 * KIB, 1).is_ok());
}
