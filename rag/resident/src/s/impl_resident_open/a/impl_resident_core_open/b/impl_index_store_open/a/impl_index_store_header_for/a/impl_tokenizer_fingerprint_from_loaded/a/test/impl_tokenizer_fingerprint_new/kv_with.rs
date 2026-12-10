use crate::b::index_header::IndexHeader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_parquet::headerParquet;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn kv_with(key: &str, value: &str) -> Vec<(String, String)> {
    headerParquet(100)
        .to_kv()
        .into_iter()
        .map(|(k, v)| if k == key { (k, value.to_string()) } else { (k, v) })
        .collect()
}
