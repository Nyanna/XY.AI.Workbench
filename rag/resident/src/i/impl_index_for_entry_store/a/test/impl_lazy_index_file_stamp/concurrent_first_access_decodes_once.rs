use std::thread::spawn;
use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_options_open::OpenOptionsOpen;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::open_index::openIndex;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn concurrent_first_access_decodes_once() {
    let ids = (0..100u64).map(|i| (i, i + 1)).collect();
    let (f, m) = openIndex(MockIndexOpen::new(ids), "concurrent", OpenOptionsOpen::default());
    let f = Arc::new(f);
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let f = f.clone();
            spawn(move || f.read(EntryId(5)))
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap().meta.len(), 1);
    }
    assert_eq!(m.decodes.load(Ordering::SeqCst), 1);
}
