use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::d::impl_stamp_signal_observer::tests::mem_index_index::MemIndexIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::d::impl_stamp_signal_observer::tests::pr_index::prIndex;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_writes_get_unique_stamps() {
    let idx = Arc::new(MemIndexIndex::new());
    let handles: Vec<_> = (0..4)
        .map(|t| {
            let idx = Arc::clone(&idx);
            thread::spawn(move || {
                (0..50)
                    .map(|i| idx.write(EntryId(t * 100 + i), prIndex(&[], b"")).unwrap())
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let mut all: Vec<Stamp> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 200);
    assert_eq!(idx.subscribe().current(), * all.last().unwrap());
}
