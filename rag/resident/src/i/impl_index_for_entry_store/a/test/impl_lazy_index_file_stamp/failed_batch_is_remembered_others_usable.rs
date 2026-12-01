use crate::a::batch_rows_index::BATCH_ROWSIndex;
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
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn failed_batch_is_remembered_others_usable() {
    let ids = (0..(BATCH_ROWSIndex as u64 * 2)).map(|i| (i, i + 1)).collect();
    let mut m = MockIndexOpen::new(ids);
    m.fail_batch_start = Some(0);
    let (f, m) = openIndex(m, "failbatch", OpenOptions::default());
    assert!(f.read_meta(EntryId(1)).is_none());
    assert!(f.read_vector(EntryId(1)).is_empty());
    assert_eq!(f.read(EntryId(1)), PayloadIndex::default());
    assert_eq!(m.decodes.load(Ordering::SeqCst), 1);
    assert!(f.read_meta(EntryId(BATCH_ROWSIndex as u64)).is_some());
}
