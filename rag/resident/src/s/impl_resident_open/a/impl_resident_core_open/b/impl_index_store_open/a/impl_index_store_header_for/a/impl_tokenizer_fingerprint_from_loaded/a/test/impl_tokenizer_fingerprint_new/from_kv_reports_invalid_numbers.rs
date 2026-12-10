use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::key_hash_version::KEY_HASH_VERSION;
use crate::a::key_max_seq_len::KEY_MAX_SEQ_LEN;
use crate::a::key_max_stamp::KEY_MAX_STAMP;
use crate::a::key_schema_version::KEY_SCHEMA_VERSION;
use crate::a::mismatch::Mismatch;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::keys::keys;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_kv::with_kv;
use std::ops::Index;

#[test]
fn from_kv_reports_invalid_numbers() {
    let h = headerIndex();
    for bad in ["abc", "", "-1", "+5", " 5", "5 ", "1.5", "18446744073709551616"] {
        for key in [
            KEY_SCHEMA_VERSION,
            KEY_MAX_STAMP,
            KEY_HASH_VERSION,
            KEY_DIMENSION,
            KEY_MAX_SEQ_LEN,
        ] {
            let m = incompatibleIndex(IndexHeader::from_kv(&with_kv(&h, key, bad)));
            assert_eq!(keys(& m), [key]);
            assert_eq!(m[0].found, bad);
        }
    }
}
