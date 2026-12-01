use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::index_fn::index;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::pr_reference::prReference;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn stamps_sorted_and_entry_set_matches() {
    let ix = index();
    for id in [5u64, 1, 3, 3] {
        ix.write(EntryId(id), prReference(&[], &[])).unwrap();
    }
    let ids: Vec<u64> = ix.stamps().iter().map(|(i, _)| i.0).collect();
    assert_eq!(ids, vec![1, 3, 5]);
    let set: Vec<u64> = ix.entry_set().iter().collect();
    assert_eq!(set, ids);
}
