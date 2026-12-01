use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::result::Result::Err;

#[test]
fn pending_space_is_not_reused() {
    let (_bk, a, _b) = setupAllocator();
    let r = a.allocate(CAP).unwrap();
    let (ev, ctl) = Event::mock();
    a.free_deferred(&r, ev).unwrap();
    assert_eq!(
        a.allocate(10), Err(AllocatorError::OutOfMemory { arena : ArenaKind::Weights,
        requested : 10, free : 0, })
    );
    ctl.complete();
    let again = a.allocate(10).unwrap();
    assert_eq!(again.offset(), 0);
    assert_eq!(a.pending_count(), 0);
}
