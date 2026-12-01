use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::d::impl_stamp_signal_observer::tests::mem_index_index::MemIndexIndex;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::d::impl_stamp_signal_observer::tests::pr_index::prIndex;
use std::cmp::PartialOrd;
use std::default::Default;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn write_read_delete() {
    let idx = MemIndexIndex::new();
    let s1 = idx.write(EntryId(7), prIndex(&[0; 8], b"m")).unwrap();
    assert!(s1 > Stamp(0));
    assert_eq!(idx.stamp(EntryId(7)), Some(s1));
    assert_eq!(&* idx.read(EntryId(7)).meta, b"m");
    let s2 = idx.delete(EntryId(7)).unwrap().unwrap();
    assert!(s2 > s1);
    assert_eq!(idx.read(EntryId(7)), PayloadIndex::default());
    assert_eq!(idx.delete(EntryId(7)).unwrap(), None);
    assert_eq!(idx.subscribe().current(), s2);
}
