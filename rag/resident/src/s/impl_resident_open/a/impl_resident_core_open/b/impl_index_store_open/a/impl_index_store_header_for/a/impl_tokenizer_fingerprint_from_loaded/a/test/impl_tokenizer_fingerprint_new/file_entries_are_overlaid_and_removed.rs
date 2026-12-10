use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_header::IndexHeader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bytes_of::bytes_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_meta_fn::file_meta;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_file::with_file;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn file_entries_are_overlaid_and_removed() {
    let (s, _) = with_file(&[(1, 5), (3, 7), (5, 9)], "overlay");
    assert!(s.path().is_some());
    assert_eq!(
        s.stamps(), vec![(EntryId(1), Stamp(5)), (EntryId(3), Stamp(7)), (EntryId(5),
        Stamp(9))]
    );
    assert_eq!(bytes_of(& s.read(EntryId(3)).vector), vec_of(3));
    assert_eq!(s.meta(EntryId(3)).map(| m | bytes_of(& m)), Some(file_meta(3)));
    assert_eq!(s.max_stamp(), Some(Stamp(9)));
    assert_eq!(s.upsert(EntryId(2), & vec_of(2), b"n"), Ok(Stamp(10)));
    assert_eq!(s.upsert(EntryId(3), & vec_of(9), b"r"), Ok(Stamp(11)));
    assert_eq!(s.remove(EntryId(5)), Ok(Some(Stamp(12))));
    assert_eq!(s.remove(EntryId(5)), Ok(None));
    assert_eq!(s.remove(EntryId(99)), Ok(None));
    assert_eq!(
        s.stamps(), vec![(EntryId(1), Stamp(5)), (EntryId(2), Stamp(10)), (EntryId(3),
        Stamp(11))]
    );
    assert_eq!(s.stamp(EntryId(5)), None);
    assert_eq!(s.stamp(EntryId(3)), Some(Stamp(11)));
    assert_eq!(s.read(EntryId(5)), PayloadIndex::default());
    assert_eq!(s.meta(EntryId(5)), None);
    assert_eq!(bytes_of(& s.read(EntryId(3)).vector), vec_of(9));
    assert_eq!(s.meta(EntryId(3)).map(| m | bytes_of(& m)), Some(b"r".to_vec()));
    assert_eq!(s.upsert(EntryId(5), & vec_of(5), b""), Ok(Stamp(13)));
    assert_eq!(s.header().max_stamp, 13);
    assert_eq!(s.change_seq(), 4);
}
