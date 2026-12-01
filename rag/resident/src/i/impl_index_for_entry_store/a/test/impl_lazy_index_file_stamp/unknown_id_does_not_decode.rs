use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_options::OpenOptions;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::open_index::openIndex;
use std::default::Default;
use std::sync::atomic::Ordering;

#[test]
fn unknown_id_does_not_decode() {
    let (f, m) = openIndex(MockIndexOpen::new(vec![(1, 1)]), "unknown", OpenOptions::default());
    assert!(f.read_vector(EntryId(7)).is_empty());
    assert!(f.read_meta(EntryId(7)).is_none());
    assert_eq!(f.read(EntryId(7)), PayloadIndex::default());
    assert_eq!(m.decodes.load(Ordering::SeqCst), 0);
}
