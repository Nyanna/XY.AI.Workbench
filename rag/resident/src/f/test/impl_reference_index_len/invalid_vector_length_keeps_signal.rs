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

#[test]
fn invalid_vector_length_keeps_signal() {
    let ix = index();
    let err = ix.write(EntryId(1), prReference(&[0; 5], &[])).unwrap_err();
    assert_eq!(err, IndexError::InvalidVectorLength { len: 5, elem_size: 4 });
    assert_eq!(ix.subscribe().current(), Stamp(0));
    assert!(ix.is_empty());
}
