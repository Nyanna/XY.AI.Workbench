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
fn available_does_not_reap() {
    let (_bk, a, _b) = setupAllocator();
    let r = a.allocate(100).unwrap();
    let (ev, ctl) = Event::mock();
    a.free_deferred(&r, ev).unwrap();
    ctl.complete();
    assert_eq!(a.available(), CAP - 100);
    assert_eq!(a.pending_count(), 1);
    assert!(a.available() <= a.capacity());
}
