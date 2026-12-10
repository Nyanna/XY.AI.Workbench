use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_max_stamp::KEY_MAX_STAMP;
use crate::a::key_model_id::KEY_MODEL_ID;
use crate::a::key_pooling::KEY_POOLING;
use crate::a::mismatch::Mismatch;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::keys::keys;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn from_kv_collects_all_problems_in_key_order() {
    let h = headerIndex();
    let kv: Vec<(String, String)> = h
        .to_kv()
        .into_iter()
        .filter(|(k, _)| k != KEY_MODEL_ID)
        .map(|(k, v)| match k.as_str() {
            KEY_MAX_STAMP => (k, "x".to_string()),
            KEY_POOLING => (k, "bad".to_string()),
            _ => (k, v),
        })
        .collect();
    let m = incompatibleIndex(IndexHeader::from_kv(&kv));
    assert_eq!(keys(& m), [KEY_MAX_STAMP, KEY_MODEL_ID, KEY_POOLING]);
}
