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
use std::cmp::PartialOrd;
use std::option::Option::None;

#[test]
fn delete_present_and_absent() {
    let ix = index();
    let s = ix.write(EntryId(1), prReference(&[], &[])).unwrap();
    let before = ix.subscribe().current();
    assert_eq!(ix.delete(EntryId(7)).unwrap(), None);
    assert_eq!(ix.subscribe().current(), before);
    let d = ix.delete(EntryId(1)).unwrap().unwrap();
    assert!(d > s);
    assert_eq!(ix.subscribe().current(), d);
    assert!(ix.stamp(EntryId(1)).is_none());
    assert!(ix.is_empty());
}
