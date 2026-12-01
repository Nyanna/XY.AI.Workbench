use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptions;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::open_index::openIndex;
use std::default::Default;

#[test]
fn duplicate_ids_rejected_and_remembered() {
    let (f, _) = openIndex(MockIndexOpen::new(vec![(1, 1), (1, 2)]), "dup", OpenOptions::default());
    let e = f.ensure_open().unwrap_err();
    assert!(matches!(e, OpenError::Unavailable { .. }));
    assert_eq!(f.stamps().unwrap_err(), e);
    assert!(f.read(EntryId(1)).vector.is_empty());
}
