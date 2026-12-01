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
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_reap_frees_each_region_once() {
    let (_bk, a, _b) = setupAllocator();
    let a = Arc::new(a);
    let (ev, ctl) = Event::mock();
    for _ in 0..32 {
        let r = a.allocate(8).unwrap();
        a.free_deferred(&r, ev.clone()).unwrap();
    }
    assert_eq!(a.pending_count(), 32);
    ctl.complete();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let a = Arc::clone(&a);
            std::thread::spawn(move || a.reap())
        })
        .collect();
    let total: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    assert_eq!(total, 32);
    assert_eq!(a.available(), CAP);
}
