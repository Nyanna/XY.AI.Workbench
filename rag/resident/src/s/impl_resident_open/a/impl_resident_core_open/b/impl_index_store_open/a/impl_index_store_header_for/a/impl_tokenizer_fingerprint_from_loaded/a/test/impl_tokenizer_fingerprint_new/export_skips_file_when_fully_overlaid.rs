use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_file::with_file;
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
