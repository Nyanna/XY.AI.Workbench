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
use std::ops::Deref;
use std::sync::atomic::Ordering;

#[test]
fn batches_decode_once() {
    let ids = (0..(BATCH_ROWSIndex as u64 + 10)).map(|i| (i, i + 1)).collect();
    let (f, m) = openIndex(MockIndexOpen::new(ids), "batches", OpenOptions::default());
    assert_eq!(&* f.read_vector(EntryId(3)), & [3, 3]);
    assert_eq!(&* f.read_meta(EntryId(4)).unwrap(), & [4]);
    assert_eq!(m.decodes.load(Ordering::SeqCst), 1);
    let p = f.read(EntryId(BATCH_ROWSIndex as u64 + 1));
    assert_eq!(p.meta.len(), 1);
    assert_eq!(m.decodes.load(Ordering::SeqCst), 2);
}
