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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bare::bare;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bytes_of::bytes_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn upsert_without_file_issues_increasing_stamps() {
    let (s, _) = bare();
    assert!(! s.is_dirty());
    assert_eq!(s.max_stamp(), None);
    assert_eq!(s.path(), None);
    let a = s.upsert(EntryId(1), &vec_of(1), b"m").unwrap();
    let b = s.upsert(EntryId(2), &vec_of(2), b"").unwrap();
    assert_eq!((a, b), (Stamp(1), Stamp(2)));
    assert!(s.is_dirty());
    assert_eq!(s.change_seq(), 2);
    assert_eq!(s.max_stamp(), Some(Stamp(2)));
    assert_eq!(s.header().max_stamp, 2);
    let p = s.read(EntryId(1));
    assert_eq!(bytes_of(& p.vector), vec_of(1));
    assert_eq!(bytes_of(& p.meta), b"m".to_vec());
    assert_eq!(s.meta(EntryId(2)).map(| m | m.len()), Some(0));
    assert_eq!(s.stamp(EntryId(1)), Some(Stamp(1)));
    assert_eq!(s.stamps(), vec![(EntryId(1), Stamp(1)), (EntryId(2), Stamp(2))]);
}
