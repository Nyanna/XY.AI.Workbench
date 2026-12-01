use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::d::event::Event;
use crate::b::free_error::FreeError;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;

#[test]
fn reap_drops_entry_for_invalid_region_without_counting() {
    let (bk, a, _b) = setupAllocator();
    let r = a.allocate(50).unwrap();
    let (ev, ctl) = Event::mock();
    a.free_deferred(&r, ev).unwrap();
    bk.free(ArenaKind::Weights, &r).unwrap();
    ctl.complete();
    assert_eq!(a.reap(), 0);
    assert_eq!(a.pending_count(), 0);
    assert_eq!(a.available(), CAP);
}
