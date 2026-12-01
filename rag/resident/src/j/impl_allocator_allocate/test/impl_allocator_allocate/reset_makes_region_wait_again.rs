use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::e::bookkeeping::Bookkeeping;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;

#[test]
fn reset_makes_region_wait_again() {
    let (_bk, a, _b) = setupAllocator();
    let r1 = a.allocate(10).unwrap();
    let r2 = a.allocate(10).unwrap();
    let (e1, c1) = Event::mock();
    let (e2, c2) = Event::mock();
    a.free_deferred(&r1, e1).unwrap();
    a.free_deferred(&r2, e2).unwrap();
    c1.complete();
    c2.complete();
    c1.reset();
    assert_eq!(a.reap(), 1);
    assert!(a.is_live(& r1));
    assert!(! a.is_live(& r2));
    c1.complete();
    c1.reset();
    assert_eq!(a.reap(), 0);
    assert_eq!(a.pending_count(), 1);
}
