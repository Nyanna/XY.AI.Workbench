use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::vec_of::vec_of;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::with_file::with_file;
use std::ops::Index;

#[test]
fn export_skips_file_when_fully_overlaid() {
    let (s, checks) = with_file(&[(1, 1)], "export_overlaid");
    s.upsert(EntryId(1), &vec_of(5), b"").unwrap();
    checks.fail_stored("io");
    let exported = s.export().unwrap().unwrap();
    assert_eq!(exported.entries.len(), 1);
    assert_eq!(exported.entries[0].stamp, Stamp(2));
}
