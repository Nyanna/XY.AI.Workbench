use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::index_fn::index;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::pr_reference::prReference;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::iter::Extend;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn parallel_writers_strictly_monotonic() {
    let ix = Arc::new(index());
    let handles: Vec<_> = (0..4u64)
        .map(|t| {
            let ix = ix.clone();
            thread::spawn(move || {
                (0..100u64)
                    .map(|i| ix.write(EntryId(t * 1000 + i % 10), prReference(&[0; 4], &[])).unwrap())
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let mut all = Vec::new();
    for h in handles {
        let v = h.join().unwrap();
        assert!(v.windows(2).all(|w| w[0] < w[1]));
        all.extend(v);
    }
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 400);
    assert_eq!(ix.subscribe().current(), *all.last().unwrap());
}
