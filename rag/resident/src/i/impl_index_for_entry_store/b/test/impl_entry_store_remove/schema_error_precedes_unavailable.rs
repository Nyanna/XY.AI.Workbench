use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::unavailable_entry::unavailableEntry;
use std::result::Result::Err;

#[test]
fn schema_error_precedes_unavailable() {
    let s = unavailableEntry();
    assert!(matches!(s.upsert(EntryId(1), & [], b""), Err(EntryError::Schema { .. })));
}
