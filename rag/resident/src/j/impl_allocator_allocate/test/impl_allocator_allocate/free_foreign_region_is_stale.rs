use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::e::bookkeeping::Bookkeeping;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::result::Result::Err;

#[test]
fn free_foreign_region_is_stale() {
    let (_bk, a, b) = setupAllocator();
    let r = b.allocate(64).unwrap();
    assert_eq!(a.free(& r), Err(AllocatorError::StaleRegion));
    let (ev, _c) = Event::mock();
    assert_eq!(a.free_deferred(& r, ev), Err(AllocatorError::StaleRegion));
    assert!(b.is_live(& r));
    assert_eq!(b.available(), 512 - 64);
}
