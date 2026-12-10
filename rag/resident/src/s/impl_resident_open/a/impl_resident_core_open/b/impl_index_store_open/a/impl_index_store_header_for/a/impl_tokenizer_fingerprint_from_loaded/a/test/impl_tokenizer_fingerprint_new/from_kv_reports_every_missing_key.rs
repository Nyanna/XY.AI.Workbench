use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_pooling::KEY_POOLING;
use crate::a::key_schema_version::KEY_SCHEMA_VERSION;
use crate::a::mismatch::Mismatch;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::keys::keys;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::string::String;
use std::vec::Vec;

#[test]
fn from_kv_reports_every_missing_key() {
    let m = incompatibleIndex(IndexHeader::from_kv(&[]));
    assert_eq!(m.len(), 16);
    assert!(m.iter().all(| m | m.found == "<fehlt>"));
    let expected: HashMap<&str, &str> = m
        .iter()
        .map(|m| (m.key.as_str(), m.expected.as_str()))
        .collect();
    assert_eq!(expected[KEY_SCHEMA_VERSION], "u64");
    assert_eq!(expected[KEY_POOLING], "masked_mean|per_token");
    let order: Vec<String> = headerIndex().to_kv().into_iter().map(|(k, _)| k).collect();
    assert_eq!(keys(& m), order);
}
