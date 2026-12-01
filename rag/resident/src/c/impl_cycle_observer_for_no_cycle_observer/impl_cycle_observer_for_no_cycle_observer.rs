use crate::a::cycle_guard::CycleGuard;
use crate::b::cycle_observer::CycleObserver;
use crate::a::index_id::IndexId;
use crate::c::impl_cycle_observer_for_no_cycle_observer::a::no_cycle_observer::NoCycleObserver;
use std::boxed::Box;

impl CycleObserver for NoCycleObserver {
    fn enter(&self, _index_id: &IndexId, _cycle: &str) -> Box<dyn CycleGuard> {
        Box::new(())
    }
}
