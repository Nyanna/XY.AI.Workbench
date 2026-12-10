use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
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
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn replace_and_reinsert_get_new_stamps() {
    let (s, _) = bare();
    assert_eq!(s.upsert(EntryId(1), & vec_of(1), b"a"), Ok(Stamp(1)));
    assert_eq!(s.upsert(EntryId(1), & vec_of(2), b"b"), Ok(Stamp(2)));
    assert_eq!(bytes_of(& s.read(EntryId(1)).vector), vec_of(2));
    assert_eq!(s.remove(EntryId(1)), Ok(Some(Stamp(3))));
    assert_eq!(s.upsert(EntryId(1), & vec_of(3), b"c"), Ok(Stamp(4)));
    assert_eq!(s.stamp(EntryId(1)), Some(Stamp(4)));
    assert_eq!(s.change_seq(), 4);
}
