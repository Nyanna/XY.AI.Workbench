use crate::a::access_kind::AccessKind;
use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptions;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::open_index::openIndex;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn stamps_sorted_without_decoding() {
    let (f, m) = openIndex(
        MockIndexOpen::new(vec![(9, 3), (2, 7), (5, 1)]),
        "sorted",
        OpenOptions::default(),
    );
    let s = f.stamps().unwrap();
    assert_eq!(
        s, vec![(EntryId(2), Stamp(7)), (EntryId(5), Stamp(1)), (EntryId(9), Stamp(3))]
    );
    assert_eq!(f.stamp(EntryId(9)).unwrap(), Some(Stamp(3)));
    assert_eq!(f.stamp(EntryId(4)).unwrap(), None);
    assert_eq!(m.decodes.load(Ordering::SeqCst), 0);
    assert_eq!(f.access_kind().unwrap(), AccessKind::Mmap);
    assert_eq!(f.stamp_counter().unwrap().max_raw(), Some(7));
}
