use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget::Budget;
use crate::i::cpu_backend::CpuBackend;
use crate::d::event::Event;
use crate::k::impl_cpu_backend_write::tests::g_::G;
use crate::k::impl_cpu_backend_write::tests::kib::KIB;
use crate::e::memory_backend::MemoryBackend;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::k::impl_cpu_backend_write::tests::backend_cpu::backendCpu;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn usable_as_trait_object() {
    let b: Arc<dyn MemoryBackend> = Arc::new(backendCpu());
    let r = b.allocate(Weights, 10, 1).unwrap();
    assert_eq!(r.len(), G);
    assert_eq!(r.offset() % G, 0);
    assert_eq!(b.available(ArenaKind::Weights), Ok(64 * KIB - G));
    let budget = b.budget().unwrap();
    assert_eq!(budget.free, budget.total - G);
    let (ev, ctl) = Event::mock();
    b.free_deferred(&r, ev).unwrap();
    assert_eq!(b.free(& r), Err(BackendErrorMemory::StaleRegion));
    ctl.complete();
    let again = b.allocate(Weights, 10, 1).unwrap();
    b.free(&again).unwrap();
    assert_eq!(b.available(ArenaKind::Weights), Ok(64 * KIB));
}
