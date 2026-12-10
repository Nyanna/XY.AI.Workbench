use crate::c::decode_error::DecodeError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::verify_error_fn::verify_error;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::clone::Clone;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;

#[test]
fn verify_detects_checksum_deviations() {
    let clean = rows(6);
    let good = clean[3].stored_checksum();
    let mut flipped = clean.clone();
    flipped[3].checksum = Some(good);
    flipped[3].vector[1] ^= 0x0100;
    let bytes = write_fileParquet(6, &flipped, 4);
    match verify_error(&bytes, 6) {
        DecodeError::Checksum { row, entry_id, stored, computed } => {
            assert_eq!((row, entry_id, stored), (3, 40, good));
            assert_ne!(computed, good);
        }
        other => panic!("{other:?}"),
    }
    let mut moved = clean.clone();
    moved[5].checksum = Some(clean[5].stored_checksum());
    moved[5].end += 1;
    match verify_error(&write_fileParquet(6, &moved, 4), 6) {
        DecodeError::Checksum { row, entry_id, .. } => {
            assert_eq!((row, entry_id), (5, 60))
        }
        other => panic!("{other:?}"),
    }
    let mut stored = clean.clone();
    stored[0].checksum = Some(clean[0].stored_checksum() ^ 1);
    match verify_error(&write_fileParquet(6, &stored, 4), 6) {
        DecodeError::Checksum { row, entry_id, stored: s, computed } => {
            assert_eq!((row, entry_id), (0, 10));
            assert_eq!(s, computed ^ 1);
        }
        other => panic!("{other:?}"),
    }
}
