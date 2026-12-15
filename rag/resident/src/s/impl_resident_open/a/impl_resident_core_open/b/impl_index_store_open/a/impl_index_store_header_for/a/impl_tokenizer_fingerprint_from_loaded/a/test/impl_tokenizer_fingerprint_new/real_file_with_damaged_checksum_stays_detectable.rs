use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_row::FileRow;
use crate::a::stamp::Stamp;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::f16_vector::f16_vector;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::real_store::real_store;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::vec::Vec;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError::Entry;

#[test]
fn real_file_with_damaged_checksum_stays_detectable() {
    let mut rows: Vec<FileRow> = (1..=3).map(|i| FileRow::new(i, i)).collect();
    rows[1].checksum = Some(1234);
    let s = real_store(&rows, "real_bad", false);
    match s.verify() {
        Err(Entry { entry, cause }) => {
            assert_eq!(entry, EntryId(2));
            assert!(cause.contains("checksum mismatch"), "{cause}");
        }
        other => panic!("unexpected {other:?}"),
    }
    s.upsert(EntryId(9), &f16_vector(1.0), b"").unwrap();
    let exported = s.export().unwrap().unwrap();
    let damaged = exported.entries.iter().find(|e| e.id == EntryId(2)).unwrap();
    assert_eq!(damaged.checksum, 1234);
}
