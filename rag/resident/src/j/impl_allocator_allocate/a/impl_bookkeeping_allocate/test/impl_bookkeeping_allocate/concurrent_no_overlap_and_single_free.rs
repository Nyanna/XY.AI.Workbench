use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::free_error::FreeError;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::w_bookkeeping::WBookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::setup_bookkeeping::setupBookkeeping;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_no_overlap_and_single_free() {
    let b = Arc::new(setupBookkeeping(1000));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let b = b.clone();
            std::thread::spawn(move || {
                (0..20).filter_map(|_| b.allocate(WBookkeeping, 10).ok()).collect::<Vec<_>>()
            })
        })
        .collect();
    let mut all: Vec<RegionHandle> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    all.sort_by_key(|r| r.offset());
    for w in all.windows(2) {
        assert!(w[0].offset() + w[0].len() <= w[1].offset());
    }
    assert!(b.live_bytes(WBookkeeping) <= 1000);

    let r = all[0];
    let results: Vec<_> = (0..4)
        .map(|_| {
            let b = b.clone();
            std::thread::spawn(move || b.free(WBookkeeping, &r))
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect();
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert!(results
        .iter()
        .filter_map(|r| r.as_ref().err())
        .all(|e| *e == FreeError::AlreadyFreed));
}
