#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_entry::DIMEntry;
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
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::time::Duration;

#[test]
fn schema_errors_change_nothing() {
    let (s, _) = bare();
    let mut observer = s.subscribe();
    for len in [0, 2, DIMEntry * 2 - 1, DIMEntry * 2 + 1] {
        assert_eq!(
            s.upsert(EntryId(1), & vec![0u8; len], b""), Err(EntryError::Schema {
            expected : DIMEntry * 2, found : len })
        );
    }
    assert_eq!(s.change_seq(), 0);
    assert!(! s.is_dirty());
    assert_eq!(s.max_stamp(), None);
    assert!(s.stamps().is_empty());
    assert_eq!(observer.wait_newer(Some(Duration::from_millis(20))), None);
}
