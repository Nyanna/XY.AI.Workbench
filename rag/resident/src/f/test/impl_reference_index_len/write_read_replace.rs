use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::index_fn::index;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::pr_reference::prReference;
use std::cmp::PartialOrd;
use std::default::Default;
use std::ops::Deref;
use std::option::Option::Some;

#[test]
fn write_read_replace() {
    let ix = index();
    assert!(ix.is_empty());
    let s1 = ix.write(EntryId(1), prReference(&[1; 8], b"a")).unwrap();
    assert!(s1 > Stamp(0));
    let p = ix.read(EntryId(1));
    assert_eq!(&*p.vector, &[1u8; 8][..]);
    assert_eq!(&*p.meta, b"a");
    let s2 = ix.write(EntryId(1), prReference(&[], b"b")).unwrap();
    assert!(s2 > s1);
    assert_eq!(ix.len(), 1);
    assert_eq!(ix.stamp(EntryId(1)), Some(s2));
    assert!(ix.read(EntryId(1)).vector.is_empty());
    assert_eq!(ix.read(EntryId(9)), PayloadIndex::default());
    assert_eq!(p.vector.len(), 8);
}
