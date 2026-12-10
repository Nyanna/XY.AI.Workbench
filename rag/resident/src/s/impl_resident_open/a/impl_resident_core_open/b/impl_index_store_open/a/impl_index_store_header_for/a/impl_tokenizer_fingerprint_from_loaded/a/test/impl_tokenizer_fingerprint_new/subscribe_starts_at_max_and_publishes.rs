use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_file::with_file;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn subscribe_starts_at_max_and_publishes() {
    let (s, _) = with_file(&[(1, 5)], "subscribe");
    let mut observer = s.subscribe();
    assert_eq!(observer.current(), Stamp(5));
    let stamp = s.upsert(EntryId(2), &vec_of(2), b"").unwrap();
    assert_eq!(observer.wait_newer(Some(Duration::from_millis(500))), Some(stamp));
    s.remove(EntryId(2)).unwrap();
    assert_eq!(observer.wait_newer(Some(Duration::from_millis(500))), Some(Stamp(7)));
    assert_eq!(s.subscribe().current(), Stamp(7));
}
