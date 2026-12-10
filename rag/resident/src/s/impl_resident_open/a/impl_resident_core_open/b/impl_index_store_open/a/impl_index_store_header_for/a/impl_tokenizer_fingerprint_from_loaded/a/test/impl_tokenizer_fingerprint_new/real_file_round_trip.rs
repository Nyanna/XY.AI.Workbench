use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_row::FileRow;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bytes_of::bytes_of;
use crate::d::compute_checksum_parts::compute_checksum_parts;
use crate::d::encode_meta_parts::encode_meta_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::f16_vector::f16_vector;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::real_store::real_store;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn real_file_round_trip() {
    let rows: Vec<FileRow> = (1..=3).map(|i| FileRow::new(i, i)).collect();
    let s = real_store(&rows, "real_ok", true);
    assert_eq!(s.verify(), Ok(()));
    assert_eq!(s.max_stamp(), Some(Stamp(3)));
    assert_eq!(s.meta(EntryId(1)).map(| m | bytes_of(& m)), Some(rows[0].meta()));
    let vector = f16_vector(50.0);
    let meta = crate::d::encode_meta_parts::encode_meta_parts("x.txt", 0, 5);
    assert_eq!(s.upsert(EntryId(2), & vector, & meta), Ok(Stamp(4)));
    assert_eq!(s.remove(EntryId(3)), Ok(Some(Stamp(5))));
    assert_eq!(s.verify(), Ok(()));
    let exported = s.export().unwrap().unwrap();
    assert_eq!(exported.max_stamp, 5);
    assert_eq!(exported.entries.len(), 2);
    assert_eq!(exported.entries[0].id, EntryId(1));
    assert_eq!(exported.entries[0].checksum, rows[0].stored_checksum());
    assert_eq!(bytes_of(& exported.entries[0].vector), rows[0].vector);
    assert_eq!(exported.entries[1].stamp, Stamp(4));
    assert_eq!(
        exported.entries[1].checksum, compute_checksum_parts(& vector, "x.txt", 0, 5)
    );
}
