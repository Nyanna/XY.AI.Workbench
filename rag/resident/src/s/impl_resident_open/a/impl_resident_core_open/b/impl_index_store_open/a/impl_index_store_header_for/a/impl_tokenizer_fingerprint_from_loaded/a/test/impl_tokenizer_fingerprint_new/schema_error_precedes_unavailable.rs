use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::unavailable_entry::unavailableEntry;
use std::result::Result::Err;

#[test]
fn schema_error_precedes_unavailable() {
    let s = unavailableEntry();
    assert!(matches!(s.upsert(EntryId(1), & [], b""), Err(EntryError::Schema { .. })));
}
