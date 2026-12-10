use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bare::bare;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::time::Duration;

#[test]
fn remove_of_missing_entry_changes_nothing() {
    let (s, _) = bare();
    let mut observer = s.subscribe();
    assert_eq!(s.remove(EntryId(7)), Ok(None));
    assert!(! s.is_dirty());
    assert_eq!(s.change_seq(), 0);
    assert_eq!(observer.wait_newer(Some(Duration::from_millis(20))), None);
    s.upsert(EntryId(7), &vec_of(7), b"").unwrap();
    assert_eq!(s.remove(EntryId(7)), Ok(Some(Stamp(2))));
    assert_eq!(s.remove(EntryId(7)), Ok(None));
    assert_eq!(s.read(EntryId(7)), PayloadIndex::default());
    assert_eq!(s.meta(EntryId(7)), None);
    assert_eq!(s.stamp(EntryId(7)), None);
    assert!(s.stamps().is_empty());
    assert_eq!(s.change_seq(), 2);
}
