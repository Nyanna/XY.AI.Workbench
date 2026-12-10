use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bare::bare;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::time::Duration;

#[test]
fn checksum_failure_changes_nothing() {
    let (s, _) = bare();
    let mut observer = s.subscribe();
    assert_eq!(
        s.upsert(EntryId(1), & vec_of(1), b"bad"), Err(EntryError::Meta("rejected"
        .into()))
    );
    assert!(! s.is_dirty());
    assert_eq!(s.max_stamp(), None);
    assert_eq!(observer.wait_newer(Some(Duration::from_millis(20))), None);
    assert_eq!(s.upsert(EntryId(1), & vec_of(1), b"ok"), Ok(Stamp(1)));
}
