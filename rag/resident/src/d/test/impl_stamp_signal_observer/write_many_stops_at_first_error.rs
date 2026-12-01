use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::d::impl_stamp_signal_observer::tests::mem_index_index::MemIndexIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::d::impl_stamp_signal_observer::tests::pr_index::prIndex;
use std::cmp::PartialOrd;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn write_many_stops_at_first_error() {
    let idx = MemIndexIndex::new();
    let good = [0u8; 4];
    let bad = [0u8; 5];
    let items = [
        (EntryId(2), prIndex(&good, b"")),
        (EntryId(1), prIndex(&bad, b"")),
        (EntryId(3), prIndex(&good, b"")),
    ];
    assert!(idx.write_many(& items).is_err());
    assert_eq!(idx.stamps().len(), 1);
    let ok = idx
        .write_many(&[(EntryId(5), prIndex(&good, b"")), (EntryId(4), prIndex(&good, b""))])
        .unwrap();
    assert!(ok[0].1 < ok[1].1);
    let ids: Vec<_> = idx.stamps().iter().map(|s| s.0).collect();
    assert_eq!(ids, vec![EntryId(2), EntryId(4), EntryId(5)]);
}
