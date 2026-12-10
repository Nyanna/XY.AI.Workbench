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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bare::bare;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn export_without_file_is_sorted() {
    let (s, _) = bare();
    for id in [5u64, 2, 9] {
        s.upsert(EntryId(id), &vec_of(id as u8), b"").unwrap();
    }
    s.remove(EntryId(9)).unwrap();
    let exported = s.export().unwrap().unwrap();
    let ids: Vec<u64> = exported.entries.iter().map(|e| e.id.0).collect();
    assert_eq!(ids, vec![2, 5]);
    assert_eq!((exported.seq, exported.max_stamp), (4, 4));
}
