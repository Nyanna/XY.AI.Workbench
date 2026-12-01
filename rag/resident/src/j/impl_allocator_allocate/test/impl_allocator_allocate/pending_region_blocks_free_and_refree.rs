use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::e::bookkeeping::Bookkeeping;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn pending_region_blocks_free_and_refree() {
    let (_bk, a, _b) = setupAllocator();
    let r = a.allocate(100).unwrap();
    let (ev, _ctl) = Event::mock();
    a.free_deferred(&r, ev.clone()).unwrap();
    assert_eq!(a.free(& r), Err(AllocatorError::StaleRegion));
    assert_eq!(a.free_deferred(& r, ev), Err(AllocatorError::StaleRegion));
    assert_eq!(a.pending_count(), 1);
    assert!(a.is_live(& r));
}
