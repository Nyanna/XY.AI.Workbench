use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::e::bookkeeping::Bookkeeping;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::e::pending::Pending;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn poisoned_lock_is_recoveredAllocator() {
    let (_bk, a, _b) = setupAllocator();
    let a = Arc::new(a);
    let a2 = Arc::clone(&a);
    let _ = std::thread::spawn(move || {
            let _g = a2.pending.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert!(a.pending.is_poisoned());
    let r = a.allocate(10).unwrap();
    let (ev, ctl) = Event::mock();
    ctl.complete();
    a.free_deferred(&r, ev).unwrap();
    assert_eq!(a.pending_count(), 0);
    assert_eq!(a.reap(), 0);
}
