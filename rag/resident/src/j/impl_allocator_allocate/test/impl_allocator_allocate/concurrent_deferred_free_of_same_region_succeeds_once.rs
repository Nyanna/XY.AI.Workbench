use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::e::bookkeeping::Bookkeeping;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::clone::Clone;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::Ordering;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn concurrent_deferred_free_of_same_region_succeeds_once() {
    let (_bk, a, _b) = setupAllocator();
    let a = Arc::new(a);
    let r = a.allocate(64).unwrap();
    let ok = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let a = Arc::clone(&a);
            let ok = Arc::clone(&ok);
            spawn(move || {
                let (ev, _ctl) = Event::mock();
                match a.free_deferred(&r, ev) {
                    Ok(()) => {
                        ok.fetch_add(1, SeqCst);
                    }
                    Err(e) => assert_eq!(e, AllocatorError::StaleRegion),
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(ok.load(Ordering::SeqCst), 1);
    assert_eq!(a.pending_count(), 1);
}
