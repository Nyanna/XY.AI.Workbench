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

#[test]
fn invalid_length_leaves_state() {
    let idx = MemIndexIndex::new();
    let err = idx.write(EntryId(1), prIndex(&[0; 3], b"")).unwrap_err();
    assert_eq!(err, IndexError::InvalidVectorLength { len : 3, elem_size : 4 });
    assert!(idx.stamps().is_empty());
    assert_eq!(idx.subscribe().current(), Stamp(0));
    assert!(idx.write(EntryId(1), prIndex(& [], b"")).is_ok());
}
