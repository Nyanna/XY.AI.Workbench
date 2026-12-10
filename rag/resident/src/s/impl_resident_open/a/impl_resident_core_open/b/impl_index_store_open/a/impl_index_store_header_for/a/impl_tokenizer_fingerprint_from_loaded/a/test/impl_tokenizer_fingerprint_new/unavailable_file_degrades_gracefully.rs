use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::index_header::IndexHeader;
use crate::a::open_error::OpenError;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::unavailable_entry::unavailableEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn unavailable_file_degrades_gracefully() {
    let s = unavailableEntry();
    assert!(
        matches!(s.upsert(EntryId(1), & vec_of(1), b""), Err(EntryError::Unavailable(_)))
    );
    assert!(matches!(s.remove(EntryId(1)), Err(EntryError::Unavailable(_))));
    assert!(
        matches!(s.write(EntryId(1), PayloadRef { vector : & vec_of(1), meta : b"" }),
        Err(IndexError::Backend(_)))
    );
    assert!(matches!(s.delete(EntryId(1)), Err(IndexError::Backend(_))));
    assert_eq!(s.max_stamp(), None);
    assert_eq!(s.subscribe().current(), Stamp(0));
    assert_eq!(s.header().max_stamp, 0);
    assert!(s.stamps().is_empty());
    assert_eq!(s.stamp(EntryId(1)), None);
    assert_eq!(s.read(EntryId(1)), PayloadIndex::default());
    assert_eq!(s.meta(EntryId(1)), None);
    assert!(! s.is_dirty());
    assert!(matches!(s.verify(), Err(VerifyError::Unavailable(_))));
    assert_eq!(s.export(), Ok(None));
}
