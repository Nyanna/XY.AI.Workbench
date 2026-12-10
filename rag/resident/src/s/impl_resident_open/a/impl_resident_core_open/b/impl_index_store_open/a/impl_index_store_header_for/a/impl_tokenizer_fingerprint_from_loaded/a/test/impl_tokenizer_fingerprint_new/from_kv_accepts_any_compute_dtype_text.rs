use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_compute_dtype::KEY_COMPUTE_DTYPE;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_kv::with_kv;

#[test]
fn from_kv_accepts_any_compute_dtype_text() {
    let h = headerIndex();
    let parsed = IndexHeader::from_kv(&with_kv(&h, KEY_COMPUTE_DTYPE, "")).unwrap();
    assert_eq!(parsed.compute_dtype, "");
}
