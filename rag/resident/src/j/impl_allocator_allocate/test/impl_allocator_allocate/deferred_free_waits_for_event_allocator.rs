use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::e::bookkeeping::Bookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;

#[test]
fn deferred_free_waits_for_eventAllocator() {
    let (_bk, a, _b) = setupAllocator();
    let r = a.allocate(300).unwrap();
    let (ev, ctl) = Event::mock();
    a.free_deferred(&r, ev).unwrap();
    assert_eq!(a.pending_count(), 1);
    assert!(a.is_live(& r));
    assert_eq!(a.available(), CAP - 300);
    assert_eq!(a.reap(), 0);
    ctl.complete();
    assert_eq!(a.reap(), 1);
    assert_eq!(a.pending_count(), 0);
    assert!(! a.is_live(& r));
    assert_eq!(a.available(), CAP);
    assert_eq!(a.reap(), 0);
}
