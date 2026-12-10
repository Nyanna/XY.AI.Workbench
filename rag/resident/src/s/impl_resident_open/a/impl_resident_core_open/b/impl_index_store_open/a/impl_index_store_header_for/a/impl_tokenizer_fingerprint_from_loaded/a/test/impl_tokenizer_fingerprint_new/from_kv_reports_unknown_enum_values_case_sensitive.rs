use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_hash_algorithm::KEY_HASH_ALGORITHM;
use crate::a::key_normalization::KEY_NORMALIZATION;
use crate::a::key_pooling::KEY_POOLING;
use crate::a::key_storage_dtype::KEY_STORAGE_DTYPE;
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
fn from_kv_reports_unknown_enum_values_case_sensitive() {
    let h = headerIndex();
    let cases = [
        (KEY_POOLING, "cls"),
        (KEY_POOLING, "MASKED_MEAN"),
        (KEY_NORMALIZATION, "L2"),
        (KEY_HASH_ALGORITHM, "fast64"),
        (KEY_STORAGE_DTYPE, "f16"),
        (KEY_STORAGE_DTYPE, "F64"),
    ];
    for (key, value) in cases {
        let m = incompatibleIndex(IndexHeader::from_kv(&with_kv(&h, key, value)));
        assert_eq!(keys(& m), [key]);
        assert_eq!(m[0].found, value);
    }
}
