use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::e::bookkeeping::Bookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;

#[test]
fn cpu_event_signal() {
    let (_bk, a, _b) = setupAllocator();
    let r = a.allocate(50).unwrap();
    let (ev, sig) = Event::cpu();
    a.free_deferred(&r, ev).unwrap();
    assert_eq!(a.reap(), 0);
    sig.signal();
    assert_eq!(a.reap(), 1);
    assert_eq!(a.available(), CAP);
}
